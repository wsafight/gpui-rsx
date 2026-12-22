import { decodeSample, encodeSample } from '../playground-share';

type Preset = { id: string; label: string; tailwind: boolean; theme: string; source: string };
type Diagnostic = { start: number; end: number; message: string; severity?: string; target?: 'theme' };

const root = document.querySelector<HTMLElement>('.rsx-playground');
if (root) {
  const messages = JSON.parse(root.dataset.messages!) as Record<string, string>;
  const presets = JSON.parse(root.dataset.presets!) as Preset[];

  const source = document.querySelector<HTMLTextAreaElement>('#rsx-source')!;
  const theme = document.querySelector<HTMLTextAreaElement>('#rsx-theme')!;
  const strict = document.querySelector<HTMLInputElement>('#rsx-strict')!;
  const tailwind = document.querySelector<HTMLInputElement>('#rsx-tailwind')!;
  const status = document.querySelector<HTMLElement>('#rsx-status')!;
  const expansionPanel = document.querySelector<HTMLDetailsElement>('.expansion-panel')!;
  const expansion = document.querySelector<HTMLElement>('#rsx-expansion')!;
  const diagnostics = document.querySelector<HTMLUListElement>('#rsx-diagnostics')!;
  const preview = document.querySelector<HTMLIFrameElement>('#rsx-preview')!;
  const previewNotes = document.querySelector<HTMLDetailsElement>('#rsx-preview-notes')!;
  const previewNoteCount = document.querySelector<HTMLElement>('#rsx-preview-note-count')!;
  const previewNoteList = document.querySelector<HTMLUListElement>('#rsx-preview-note-list')!;
  const presetButtons = document.querySelectorAll<HTMLButtonElement>('[data-preset-id]');
  const cursorPos = document.querySelector<HTMLElement>('#rsx-cursor')!;
  const previewViewport = document.querySelector<HTMLElement>('.preview-viewport')!;
  const previewWidthButtons = document.querySelectorAll<HTMLButtonElement>('[data-preview-width]');
  const previewCanvasBtn = document.querySelector<HTMLButtonElement>('#rsx-preview-canvas')!;
  const formatBtn = document.querySelector<HTMLButtonElement>('#rsx-format')!;
  const resetBtn = document.querySelector<HTMLButtonElement>('#rsx-reset')!;
  const shareBtn = document.querySelector<HTMLButtonElement>('#rsx-share')!;
  const copyRustBtn = document.querySelector<HTMLButtonElement>('#rsx-copy-expansion')!;

  let activePresetId = presets[0]?.id ?? 'card';
  let previewCanvas: 'light' | 'dark' = 'light';
  let lastPreviewMarkup = '';

  const flashButton = (button: HTMLButtonElement, tempText: string, originalText: string) => {
    button.textContent = tempText;
    button.classList.add('is-flash');
    clearTimeout(Number(button.dataset.flashTimer || '0'));
    const id = window.setTimeout(() => {
      button.textContent = originalText;
      button.classList.remove('is-flash');
    }, 1500);
    button.dataset.flashTimer = String(id);
  };

  const updateCursor = () => {
    const pos = source.selectionStart ?? 0;
    const before = source.value.slice(0, pos);
    const lines = before.split('\n');
    const line = lines.length;
    const col = lines[lines.length - 1].length + 1;
    cursorPos.textContent = `Ln ${line}, Col ${col}`;
  };

  const renderPreviewFrame = (markup: string) => {
    lastPreviewMarkup = markup;
    const isDark = previewCanvas === 'dark';
    const stageBg = isDark ? '#0b1017' : '#f5f6f8';
    const stageDot = isDark ? '#1e293b' : '#d4d8df';
    const stageColor = isDark ? '#e2e8f0' : '#27272a';
    const placeholderBg = isDark ? '#1e293b' : '#f1f5f9';
    const placeholderText = isDark ? '#94a3b8' : '#475569';
    const placeholderBorder = isDark ? '#475569' : '#94a3b8';
    preview.srcdoc = `<!doctype html><html lang="${messages.previewLang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>
      :root{color-scheme:${isDark ? 'dark' : 'light'}}*{box-sizing:border-box}body{margin:0;font:14px/1.6 -apple-system,BlinkMacSystemFont,"Segoe UI","PingFang SC",sans-serif;color:${stageColor};background:${stageBg}}
      .preview-stage{min-height:100vh;display:grid;place-items:center;gap:16px;padding:28px;background-image:radial-gradient(${stageDot} .85px,transparent .85px);background-size:16px 16px}
      .rsx-placeholder{display:inline-block;padding:3px 7px;border:1px dashed ${placeholderBorder};border-radius:5px;background:${placeholderBg};color:${placeholderText};font:11px/1.6 ui-monospace,monospace}
      pre{max-width:100%;white-space:pre-wrap;overflow-wrap:anywhere}
      @media(max-width:360px){.preview-stage{padding:16px}}
      </style></head><body><main class="preview-stage">${markup}</main></body></html>`;
  };

  const bindIndentEditor = (textarea: HTMLTextAreaElement, onSave?: () => void) => {
    textarea.addEventListener('keydown', (event) => {
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 's' && onSave) {
        event.preventDefault();
        onSave();
        return;
      }
      if (event.key === 'Tab') {
        event.preventDefault();
        const start = textarea.selectionStart;
        const end = textarea.selectionEnd;
        const value = textarea.value;
        if (event.shiftKey) {
          const lineStart = value.lastIndexOf('\n', start - 1) + 1;
          const selected = value.slice(lineStart, end);
          const unindented = selected.replace(/^( {1,4}|\t)/gm, '');
          const removedBeforeStart = value.slice(lineStart, start).match(/^( {1,4}|\t)/)?.[0].length ?? 0;
          textarea.value = value.slice(0, lineStart) + unindented + value.slice(end);
          textarea.setSelectionRange(
            Math.max(lineStart, start - removedBeforeStart),
            lineStart + unindented.length,
          );
        } else if (start === end) {
          textarea.value = value.slice(0, start) + '    ' + value.slice(end);
          textarea.setSelectionRange(start + 4, start + 4);
        } else {
          const lineStart = value.lastIndexOf('\n', start - 1) + 1;
          const selected = value.slice(lineStart, end);
          const indented = selected.replace(/^/gm, '    ');
          textarea.value = value.slice(0, lineStart) + indented + value.slice(end);
          textarea.setSelectionRange(start + 4, lineStart + indented.length);
        }
        textarea.dispatchEvent(new Event('input', { bubbles: true }));
      } else if (event.key === 'Enter' && !event.metaKey && !event.ctrlKey && !event.altKey) {
        const start = textarea.selectionStart;
        const end = textarea.selectionEnd;
        const value = textarea.value;
        const lineStart = value.lastIndexOf('\n', start - 1) + 1;
        const currentLine = value.slice(lineStart, start);
        const indentMatch = currentLine.match(/^[ \t]*/);
        const baseIndent = indentMatch ? indentMatch[0] : '';
        const trimmed = currentLine.trimEnd();
        const extra = (trimmed.endsWith('{') || (trimmed.endsWith('>') && !trimmed.endsWith('/>') && !trimmed.startsWith('</'))) ? '    ' : '';
        event.preventDefault();
        const insertion = `\n${baseIndent}${extra}`;
        textarea.value = value.slice(0, start) + insertion + value.slice(end);
        const nextPos = start + insertion.length;
        textarea.setSelectionRange(nextPos, nextPos);
        textarea.dispatchEvent(new Event('input', { bubbles: true }));
      }
    });
  };

  const base = import.meta.env.BASE_URL.replace(/\/$/, '');
  const worker = new Worker(`${base}/playground/worker.js`, { type: 'module' });
  let sequence = 0;
  let timer: ReturnType<typeof setTimeout>;
  let conversionNotes: Diagnostic[] = [];

  const setStatus = (message: string, state = 'ready') => {
    status.textContent = message;
    status.dataset.state = state;
  };

  const request = (operation = 'analyze') => {
    clearTimeout(timer);
    const id = ++sequence;
    if (source.value.length > 100_000) { setStatus(messages.limit, 'error'); return; }
    if (theme.value.length > 20_000) { setStatus(messages.themeLimit, 'error'); return; }
    setStatus(messages.checking, 'checking');
    worker.postMessage({
      id,
      operation,
      source: source.value,
      strict: strict.checked,
      tailwind: tailwind.checked,
      theme: theme.value,
      includeExpansion: expansionPanel.open,
    });
  };

  expansionPanel.addEventListener('toggle', () => {
    if (expansionPanel.open) request('analyze');
  });

  const showDiagnostics = (items: Diagnostic[]) => {
    diagnostics.replaceChildren();
    document.querySelector('#rsx-diagnostic-count')!.textContent = String(items.length);
    for (const item of items) {
      const li = document.createElement('li');
      const button = document.createElement('button');
      button.type = 'button';
      button.textContent = `${messages[item.severity ?? 'review'] ?? item.severity}: ${item.message}`;
      button.dataset.severity = item.severity ?? 'review';
      button.addEventListener('click', () => {
        const editor = item.target === 'theme' ? theme : source;
        const bytes = new TextEncoder().encode(editor.value);
        const decoder = new TextDecoder();
        if (item.target === 'theme') theme.closest('details')!.open = true;
        editor.focus();
        editor.setSelectionRange(
          decoder.decode(bytes.slice(0, item.start)).length,
          decoder.decode(bytes.slice(0, item.end)).length,
        );
      });
      li.append(button);
      diagnostics.append(li);
    }
    if (!items.length) {
      const li = document.createElement('li');
      li.className = 'empty-diagnostics';
      li.textContent = messages.empty;
      diagnostics.append(li);
    }
  };

  worker.onmessage = ({ data }) => {
    if (data.id !== sequence) return;
    if (data.error) { setStatus(data.error, 'error'); return; }
    if (data.operation === 'format') {
      source.value = data.result;
      updateCursor();
      flashButton(formatBtn, messages.formatted, messages.format);
      request();
      return;
    }
    if (data.operation === 'convert') {
      if (data.result.Err) { setStatus(data.result.Err, 'error'); return; }
      const converted = data.result.Ok.rsx as string;
      source.value = converted.startsWith('rsx_tw! {\n') ? converted.slice('rsx_tw! {\n'.length, -2) : converted;
      conversionNotes = data.result.Ok.diagnostics.map((note: { message: string }) => ({
        start: 0,
        end: 0,
        message: note.message,
        severity: 'conversion',
      }));
      request();
      return;
    }
    const result = data.result;
    if (result.expansion) {
      expansion.textContent = result.expansion.Ok ?? result.expansion.Err;
    }
    const html = result.preview.Ok ?? `<pre>${String(result.preview.Err).replace(/[&<>]/g, (c: string) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' }[c]!))}</pre>`;
    const template = document.createElement('template');
    template.innerHTML = html;
    const omitted = template.content.querySelectorAll<HTMLElement>('small.rsx-placeholder[title]');
    previewNoteList.replaceChildren();
    for (const annotation of omitted) {
      const item = document.createElement('li');
      const tag = document.createElement('code');
      tag.textContent = `<${annotation.parentElement?.dataset.rsxTag ?? 'element'}>`;
      const reason = document.createElement('span');
      reason.textContent = annotation.title
        .replaceAll('attribute/behavior', messages.behavior)
        .replaceAll('dynamic class', messages.dynamic);
      item.append(tag, reason);
      previewNoteList.append(item);
      annotation.remove();
    }
    previewNotes.hidden = omitted.length === 0;
    previewNoteCount.textContent = messages.previewCount.replace('{count}', String(omitted.length));
    for (const placeholder of template.content.querySelectorAll<HTMLElement>('.rsx-placeholder')) {
      const label = placeholder.textContent ?? '';
      placeholder.textContent = ({
        '{expression}': messages.expression,
        '{children}': messages.children,
        'loop template': messages.loop,
        'unknown syntax': messages.unknown,
      } as Record<string, string>)[label] ?? label.replace(/^component: /, `${messages.component} · `);
    }
    renderPreviewFrame(template.innerHTML);
    const themeNotes: Diagnostic[] = (result.theme_diagnostics ?? []).map((message: string) => ({
      start: 0,
      end: 0,
      message,
      severity: 'error',
      target: 'theme',
    }));
    showDiagnostics([...themeNotes, ...result.diagnostics, ...conversionNotes]);
    const countMessage = messages.diagnosticsCount.replace('{count}', String(result.diagnostics.length + themeNotes.length));
    const notesMessage = conversionNotes.length ? messages.conversionCount.replace('{count}', String(conversionNotes.length)) : '';
    setStatus(
      `${countMessage} ${notesMessage} ${result.tailwind ? messages.tailwindScale : messages.pixelScale}`,
      themeNotes.length || result.diagnostics.some((item: Diagnostic) => item.severity === 'error') ? 'error' : 'ready',
    );
  };

  worker.onerror = () => { setStatus(messages.failed, 'error'); };

  const applyPreset = (presetId: string) => {
    const preset = presets.find((item) => item.id === presetId);
    if (!preset) return;
    activePresetId = preset.id;
    presetButtons.forEach((el) => el.classList.toggle('is-active', el.dataset.presetId === preset.id));
    source.value = preset.source;
    theme.value = preset.theme;
    tailwind.checked = preset.tailwind;
    conversionNotes = [];
    if (preset.theme) {
      theme.closest('details')!.open = true;
    }
    updateCursor();
    request();
  };

  presetButtons.forEach((btn) => {
    btn.addEventListener('click', () => applyPreset(btn.dataset.presetId || 'card'));
  });

  bindIndentEditor(source, () => request('format'));
  bindIndentEditor(theme);

  source.addEventListener('keyup', updateCursor);
  source.addEventListener('click', updateCursor);
  source.addEventListener('focus', updateCursor);
  source.addEventListener('input', () => {
    ++sequence;
    conversionNotes = [];
    presetButtons.forEach((el) => el.classList.remove('is-active'));
    updateCursor();
    clearTimeout(timer);
    setStatus(messages.checking, 'checking');
    timer = setTimeout(() => request(), 200);
  });

  theme.addEventListener('input', () => {
    ++sequence;
    clearTimeout(timer);
    timer = setTimeout(() => request(), 200);
  });

  strict.addEventListener('change', () => request());
  tailwind.addEventListener('change', () => request());
  formatBtn.addEventListener('click', () => request('format'));
  document.querySelector('#rsx-convert')!.addEventListener('click', () => request('convert'));
  resetBtn.addEventListener('click', () => applyPreset(activePresetId));

  previewWidthButtons.forEach((btn) => {
    btn.addEventListener('click', () => {
      const widthMode = btn.dataset.previewWidth === 'compact' ? 'compact' : 'full';
      previewViewport.dataset.width = widthMode;
      previewWidthButtons.forEach((el) => el.classList.toggle('is-active', el === btn));
    });
  });

  previewCanvasBtn.addEventListener('click', () => {
    previewCanvas = previewCanvas === 'light' ? 'dark' : 'light';
    const isDark = previewCanvas === 'dark';
    previewCanvasBtn.dataset.canvas = previewCanvas;
    previewCanvasBtn.setAttribute('aria-pressed', String(isDark));
    previewCanvasBtn.textContent = isDark ? messages.previewLight : messages.previewDark;
    if (lastPreviewMarkup) {
      renderPreviewFrame(lastPreviewMarkup);
    }
  });

  copyRustBtn.addEventListener('click', async (event) => {
    event.preventDefault();
    event.stopPropagation();
    const code = expansion.textContent ?? '';
    if (!code) return;
    try {
      await navigator.clipboard.writeText(code);
      flashButton(copyRustBtn, messages.rustCopied, messages.copyRust);
    } catch {
      // Ignore clipboard failures in restricted contexts
    }
  });

  shareBtn.addEventListener('click', async () => {
    const encoded = encodeSample({ source: source.value, strict: strict.checked, tailwind: tailwind.checked, theme: theme.value });
    if (!encoded) { setStatus(messages.tooLong, 'error'); return; }
    const url = new URL(location.href);
    url.hash = encoded;
    history.replaceState(null, '', url);
    try {
      await navigator.clipboard.writeText(url.href);
      setStatus(messages.copied);
      flashButton(shareBtn, messages.shareCopied, messages.share);
    } catch {
      setStatus(messages.address);
    }
  });

  if (location.hash) {
    const shared = decodeSample(location.hash);
    if (shared) {
      source.value = shared.source;
      theme.value = shared.theme;
      strict.checked = shared.strict;
      tailwind.checked = shared.tailwind;
      presetButtons.forEach((el) => el.classList.remove('is-active'));
    } else {
      setStatus(messages.invalid, 'error');
    }
  }

  updateCursor();
  request();
}
