import type { HelpInlineSegment } from './types';

export function parseInlineSegments(text: string): HelpInlineSegment[] {
  const segments: HelpInlineSegment[] = [];
  let plain = '';

  function flushPlain() {
    if (plain.length > 0) {
      segments.push({ kind: 'text', text: plain });
      plain = '';
    }
  }

  let index = 0;
  while (index < text.length) {
    const char = text[index];

    if (char === '`') {
      const closing = text.indexOf('`', index + 1);
      if (closing === -1) {
        plain += text.slice(index);
        break;
      }
      flushPlain();
      segments.push({ kind: 'code', text: text.slice(index + 1, closing) });
      index = closing + 1;
      continue;
    }

    if (char === '*' && text[index + 1] === '*') {
      const closing = text.indexOf('**', index + 2);
      if (closing === -1) {
        plain += text.slice(index);
        break;
      }
      flushPlain();
      segments.push({ kind: 'strong', text: text.slice(index + 2, closing) });
      index = closing + 2;
      continue;
    }

    plain += char;
    index += 1;
  }

  flushPlain();
  return segments;
}
