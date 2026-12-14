type Sample = { source: string; strict: boolean; tailwind: boolean; theme: string };

const maxLength = 16_000;

export function encodeSample(sample: Sample): string | null {
  const bytes = new TextEncoder().encode(JSON.stringify(sample));
  if (bytes.length > maxLength * 3 / 4) return null;
  return btoa(String.fromCharCode(...bytes));
}

export function decodeSample(hash: string): Sample | null {
  if (!hash.startsWith('#') || hash.length > maxLength + 1) return null;
  try {
    const bytes = Uint8Array.from(atob(hash.slice(1)), char => char.charCodeAt(0));
    const { source, strict = true, tailwind = false, theme = '' } = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes));
    if (typeof source !== 'string' || typeof theme !== 'string' ||
        typeof strict !== 'boolean' || typeof tailwind !== 'boolean') return null;
    return { source, strict, tailwind, theme };
  } catch {
    return null;
  }
}
