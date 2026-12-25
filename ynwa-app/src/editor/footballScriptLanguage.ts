import { StreamLanguage } from '@codemirror/language';
import { tags } from '@lezer/highlight';
import catalogJson from './footballScriptCatalog.json';

export interface FootballScriptCatalog {
  readonly keywords: readonly string[];
  readonly globals: readonly string[];
  readonly functions: readonly string[];
  readonly actions: readonly string[];
  readonly order_by_keys: readonly string[];
}

export const footballScriptCatalog: FootballScriptCatalog = catalogJson;

export type FootballScriptTokenClass =
  | 'keyword'
  | 'action'
  | 'function'
  | 'global'
  | 'gridCell'
  | 'string'
  | 'number'
  | 'bool'
  | 'comment'
  | 'operator'
  | 'punctuation'
  | 'bracket'
  | 'identifier'
  | 'unknown';

export interface FootballScriptToken {
  from: number;
  to: number;
  text: string;
  tokenClass: FootballScriptTokenClass;
}

interface TokenScan {
  tokenClass: FootballScriptTokenClass;
  length: number;
}

type FootballScriptState = Record<string, never>;

const keywordSet = new Set(footballScriptCatalog.keywords);
const actionSet = new Set(footballScriptCatalog.actions);
const functionSet = new Set(footballScriptCatalog.functions);
const orderByKeySet = new Set(footballScriptCatalog.order_by_keys);
const globalSet = new Set(footballScriptCatalog.globals);

const MULTI_CHAR_OPERATORS = ['...', '==', '!=', '<=', '>='] as const;

function isDigit(char: string | undefined): boolean {
  return char !== undefined && char >= '0' && char <= '9';
}

function isWordStart(char: string | undefined): boolean {
  return (
    char !== undefined &&
    ((char >= 'a' && char <= 'z') ||
      (char >= 'A' && char <= 'Z') ||
      char === '_')
  );
}

function isWordChar(char: string | undefined): boolean {
  return isWordStart(char) || isDigit(char);
}

function isGridCell(word: string): boolean {
  if (word.length < 2 || word.length > 3) {
    return false;
  }
  const column = word[0];
  if (column < 'A' || column > 'Z') {
    return false;
  }
  const rowText = word.slice(1);
  if (rowText[0] === '0') {
    return false;
  }
  for (const char of rowText) {
    if (!isDigit(char)) {
      return false;
    }
  }
  const row = Number(rowText);
  return row >= 1 && row <= 40;
}

function classifyWord(word: string): FootballScriptTokenClass {
  if (word === 'true' || word === 'false') {
    return 'bool';
  }
  if (isGridCell(word)) {
    return 'gridCell';
  }
  if (keywordSet.has(word)) {
    return 'keyword';
  }
  if (actionSet.has(word)) {
    return 'action';
  }
  if (functionSet.has(word) || orderByKeySet.has(word)) {
    return 'function';
  }
  if (globalSet.has(word)) {
    return 'global';
  }
  return 'identifier';
}

function scanToken(line: string, pos: number): TokenScan | null {
  const char = line[pos];
  if (char === undefined) {
    return null;
  }
  if (char === '#') {
    return { tokenClass: 'comment', length: line.length - pos };
  }
  if (char === '"') {
    let end = pos + 1;
    while (end < line.length) {
      if (line[end] === '\\') {
        end += end + 1 < line.length ? 2 : 1;
        continue;
      }
      if (line[end] === '"') {
        end += 1;
        break;
      }
      end += 1;
    }
    return { tokenClass: 'string', length: end - pos };
  }
  if (isDigit(char) || (char === '.' && isDigit(line[pos + 1]))) {
    let end = pos;
    while (isDigit(line[end])) {
      end += 1;
    }
    if (line[end] === '.' && isDigit(line[end + 1])) {
      end += 1;
      while (isDigit(line[end])) {
        end += 1;
      }
    }
    return { tokenClass: 'number', length: end - pos };
  }
  if (isWordStart(char)) {
    let end = pos + 1;
    while (isWordChar(line[end])) {
      end += 1;
    }
    const word = line.slice(pos, end);
    return { tokenClass: classifyWord(word), length: end - pos };
  }
  for (const operator of MULTI_CHAR_OPERATORS) {
    if (line.startsWith(operator, pos)) {
      return { tokenClass: 'operator', length: operator.length };
    }
  }
  if ('=<>+-*'.includes(char)) {
    return { tokenClass: 'operator', length: 1 };
  }
  if (':,'.includes(char)) {
    return { tokenClass: 'punctuation', length: 1 };
  }
  if ('()[]'.includes(char)) {
    return { tokenClass: 'bracket', length: 1 };
  }
  return { tokenClass: 'unknown', length: 1 };
}

export function tokenizeFootballScript(
  source: string,
): FootballScriptToken[] {
  const result: FootballScriptToken[] = [];
  let lineStart = 0;
  for (const line of source.split('\n')) {
    let pos = 0;
    while (pos < line.length) {
      if (/\s/.test(line[pos])) {
        pos += 1;
        continue;
      }
      const scanned = scanToken(line, pos);
      if (!scanned) {
        pos += 1;
        continue;
      }
      const from = lineStart + pos;
      const to = from + scanned.length;
      result.push({
        from,
        to,
        text: source.slice(from, to),
        tokenClass: scanned.tokenClass,
      });
      pos += scanned.length;
    }
    lineStart += line.length + 1;
  }
  return result;
}

export const footballScriptLanguage = StreamLanguage.define<
  FootballScriptState
>({
  name: 'footballscript',
  startState: () => ({}),
  token(stream) {
    if (stream.eatSpace()) {
      return null;
    }
    const scanned = scanToken(stream.string, stream.pos);
    if (!scanned) {
      stream.next();
      return null;
    }
    stream.pos += scanned.length;
    // `unknown` stays unstyled; emitting an unmapped tag name logs a CodeMirror warning.
    return scanned.tokenClass === 'unknown' ? null : scanned.tokenClass;
  },
  tokenTable: {
    keyword: tags.keyword,
    action: tags.typeName,
    function: tags.function(tags.variableName),
    global: tags.propertyName,
    gridCell: tags.atom,
    string: tags.string,
    number: tags.number,
    bool: tags.bool,
    comment: tags.lineComment,
    operator: tags.operator,
    punctuation: tags.punctuation,
    bracket: tags.bracket,
    identifier: tags.variableName,
  },
  languageData: {
    commentTokens: { line: '#' },
  },
});
