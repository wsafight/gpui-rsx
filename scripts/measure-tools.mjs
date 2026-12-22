import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { cpus } from 'node:os';
import path from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const cli = path.join(root, 'target/release/cargo-rsx');
const baseline = process.env.RSX_BASE_CLI && path.resolve(process.env.RSX_BASE_CLI);
const cwd = mkdtempSync(path.join(root, 'target/measure-tools-'));
const run = (cmd, args) => execFileSync(cmd, args, { cwd, maxBuffer: 64 * 1024 * 1024 });
const save = (name, data) => writeFileSync(path.join(cwd, name), data);
const report = {
  revision: run('git', ['rev-parse', 'HEAD']).toString().trim(),
  rustc: run('rustc', ['-V']).toString().trim(),
  machine: [process.platform, process.arch, cpus()[0].model],
  cli: run(cli, ['--version']).toString().trim(),
  baseline: baseline && run(baseline, ['--version']).toString().trim(),
  samples: {},
};
console.log(cwd);
function snapshot(name, data, metrics) {
  save(`${name}.out`, data);
  report.samples[name] = { ...metrics, bytes: data.length, sha256: createHash('sha256').update(data).digest('hex') };
  save('results.json', JSON.stringify(report, null, 2));
  console.log(name, metrics);
}

function compareCommand(args) {
  const samples = { candidate: [], baseline: [] };
  let output;
  const binaries = [['candidate', cli]];
  if (baseline) binaries.push(['baseline', baseline]);
  for (let round = 0; round <= 5; round++) {
    for (const [name, binary] of binaries) {
      const start = performance.now();
      const data = run(binary, args);
      const elapsed = performance.now() - start;
      output ??= data;
      assert(output.equals(data), `${name} output differs for ${args.join(' ')}`);
      if (round > 0) samples[name].push(elapsed);
    }
    binaries.reverse();
  }
  const median = times => [...times].sort((left, right) => left - right)[2];
  return { output, metrics: { ms: median(samples.candidate), baseMs: median(samples.baseline), samples } };
}

async function replay(source, line, options = {}) {
  const { sequential = false, edits = 50, reopenCycles = 0 } = options;
  const mac = process.platform === 'darwin';
  const child = spawn('/usr/bin/time', [mac ? '-l' : '-v', cli, 'lsp'], { cwd, timeout: 120000 });
  let stats = '';
  child.stderr.on('data', chunk => { stats += chunk; });
  const exit = new Promise(resolve => child.on('close', resolve));
  const stream = child.stdout[Symbol.asyncIterator]();
  let buffer = Buffer.alloc(0);
  async function receive() {
    while (true) {
      const end = buffer.indexOf('\r\n\r\n');
      if (end >= 0) {
        const length = Number(/Content-Length: (\d+)/i.exec(buffer.subarray(0, end).toString())[1]);
        if (buffer.length >= end + 4 + length) {
          const message = JSON.parse(buffer.subarray(end + 4, end + 4 + length));
          buffer = buffer.subarray(end + 4 + length);
          return message;
        }
      }
      const { value, done } = await stream.next();
      assert(!done, stats);
      buffer = Buffer.concat([buffer, value]);
    }
  }
  function send(method, params, id) {
    const data = JSON.stringify({ jsonrpc: '2.0', method, params, id });
    child.stdin.write(`Content-Length: ${Buffer.byteLength(data)}\r\n\r\n${data}`);
  }
  const uri = pathToFileURL(path.join(cwd, 'view.rs')).href;
  const character = source.split('\r\n')[line].indexOf('gap-4');
  const range = { start: { line, character }, end: { line, character: character + 5 } };
  send('initialize', {}, 1);
  assert.equal((await receive()).id, 1);
  const opened = performance.now();
  send('textDocument/didOpen', { textDocument: { uri, version: 0, text: source } });
  assert.deepEqual((await receive()).params.diagnostics, []);
  const openMs = performance.now() - opened;
  const sent = [];
  const published = [];
  let final;
  if (sequential) {
    for (let version = 1; version <= edits; version++) {
      const start = performance.now();
      const text = version === edits ? 'bogus' : version % 2 ? 'gap-8' : 'gap-4';
      send('textDocument/didChange', { textDocument: { uri, version }, contentChanges: [{ range, text }] });
      const { params } = await receive();
      assert.equal(params.version, version);
      published.push({ version, latency: performance.now() - start });
      if (version === edits) final = params.diagnostics;
    }
  } else {
    const collect = async () => {
      while (true) {
        const { params } = await receive();
        assert(params.version > (published.at(-1)?.version ?? 0));
        published.push({ version: params.version, latency: performance.now() - sent[params.version] });
        if (params.version === edits) return params.diagnostics;
      }
    };
    const result = collect();
    for (let version = 1; version <= edits; version++) {
      await delay(3);
      sent[version] = performance.now();
      const text = version === edits ? 'bogus' : version % 2 ? 'gap-8' : 'gap-4';
      send('textDocument/didChange', { textDocument: { uri, version }, contentChanges: [{ range, text }] });
    }
    final = await result;
  }
  for (let cycle = 0; cycle < reopenCycles; cycle++) {
    send('textDocument/didClose', { textDocument: { uri } });
    await receive();
    send('textDocument/didOpen', { textDocument: { uri, version: edits + cycle + 1, text: source } });
    assert.deepEqual((await receive()).params.diagnostics, []);
  }
  assert(final.length > 0);
  const lines = source.split('\r\n');
  lines[line] = lines[line].replace('gap-4', 'bogus');
  send('textDocument/didOpen', { textDocument: { uri: `${uri}.rs`, version: 1, text: lines.join('\r\n') } });
  assert.deepEqual((await receive()).params.diagnostics, final);
  send('shutdown', {}, 2);
  await receive();
  send('exit', {});
  child.stdin.end();
  assert.equal(await exit, 0, stats);
  const rss = (mac ? /(\d+)\s+maximum resident set size/ : /Maximum resident set size .*:\s*(\d+)/).exec(stats);
  const latencies = published.map(item => item.latency).sort((left, right) => left - right);
  const percentile = fraction => latencies[Math.ceil(latencies.length * fraction) - 1];
  return { inputBytes: Buffer.byteLength(source), openMs, peakBytes: Number(rss[1]) * (mac ? 1 : 1024),
    count: published.length, lastMs: published.at(-1).latency, p50: percentile(0.5), p95: percentile(0.95), published };
}

const row = index => `fn view_${index}(){rsx!{<div title="中文😀" class="gap-4">{rsx!{<span/>}}</div>};}\r\n`;
for (const size of [2, 12000]) {
  const source = Array.from({ length: size }, (_, index) => row(index)).join('');
  report[`lsp${size}`] = await replay(source, size / 2);
  if (size === 12000) {
    const headers = [
      ['noImport', '', 0],
      ['plainImport', 'use gpui_rsx::rsx;\r\n', 1],
      ['aliasedImport', 'use gpui_rsx::rsx;\r\nuse std::fmt::Result as FmtResult;\r\n', 2],
    ];
    for (const [label, header, offset] of headers) {
      const withHeader = header + source;
      report[`lsp${size}_${label}_seq`] = await replay(withHeader, size / 2 + offset, {
        sequential: true,
        edits: 65,
        reopenCycles: 2,
      });
    }
  }
  const file = `view${size}.rs`;
  save(file, source);
  for (const command of ['lint', 'fmt', 'migrate']) {
    const { output, metrics } = compareCommand([command, file, ...(command === 'lint' ? ['--json'] : [])]);
    snapshot(`${command}-${size}`, output, metrics);
  }
}

mkdirSync(path.join(cwd, 'src'));
save('Cargo.toml', `[workspace]
[package]
name = "rsx-measure"
version = "0.0.0"
edition = "2024"
[dependencies]
gpui = { package = "gpui-rsx-gpui-stub", path = "../../crates/gpui-stub" }
gpui-rsx = { path = "../.." }
`);
save('src/main.rs', 'fn main() {}');
run('cargo', ['build', '--offline', '--quiet']);
for (const count of [1, 32]) {
  for (const kind of ['static', 'dynamic', 'shared']) {
    const shared = kind === 'shared';
    save('rsx.toml', shared ? '[options]\ndynamic-runtime = "rsx_runtime"\n' : '');
    const body = `<div class=${kind === 'static' ? '"flex gap-4"' : '{classes}'}/>`;
    const invocation = `let _ = gpui_rsx::rsx!{${body}};\n`;
    save('src/main.rs', `use gpui::*;
${shared ? 'gpui_rsx::rsx_runtime!();' : ''}
fn main() {
    ${kind === 'static' ? '' : 'let classes = "flex gap-4";'}
    ${invocation.repeat(count)}
    print!("{}", gpui_rsx::rsx_expand!{${body}});
}`);
    const start = performance.now();
    run('cargo', ['build', '--offline', '--locked', '--quiet']);
    const ms = performance.now() - start;
    const output = run('./target/debug/rsx-measure', []);
    snapshot(`${kind}-${count}`, output, { ms, callSiteBytes: output.length * count });
  }
}
