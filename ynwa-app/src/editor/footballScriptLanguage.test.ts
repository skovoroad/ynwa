import { describe, expect, it } from 'vitest';
import {
  footballScriptCatalog,
  tokenizeFootballScript,
  type FootballScriptCatalog,
  type FootballScriptTokenClass,
} from './footballScriptLanguage';

const catalog: FootballScriptCatalog = footballScriptCatalog;

function tokens(source: string): Array<[string, FootballScriptTokenClass]> {
  return tokenizeFootballScript(source).map((token) => [
    token.text,
    token.tokenClass,
  ]);
}

const CATALOG_SECTIONS = [
  'keywords',
  'globals',
  'functions',
  'actions',
  'order_by_keys',
] as const;

function catalogWordCases(): Array<[string, FootballScriptTokenClass]> {
  const cases: Array<[string, FootballScriptTokenClass]> = [];
  for (const keyword of catalog.keywords) {
    cases.push([
      keyword,
      keyword === 'true' || keyword === 'false' ? 'bool' : 'keyword',
    ]);
  }
  for (const action of catalog.actions) {
    cases.push([action, 'action']);
  }
  for (const fn of catalog.functions) {
    cases.push([fn, 'function']);
  }
  for (const key of catalog.order_by_keys) {
    cases.push([key, 'function']);
  }
  for (const global of catalog.globals) {
    cases.push([global, 'global']);
  }
  return cases;
}

describe('FootballScript catalog structural integrity', () => {
  it('contains exactly the 26 reserved keywords without block and use', () => {
    expect(catalog.keywords).toHaveLength(26);
    expect(catalog.keywords).not.toContain('block');
    expect(catalog.keywords).not.toContain('use');
  });

  it.each(CATALOG_SECTIONS)('%s is non-empty, sorted, and duplicate-free', (section) => {
    const entries = catalog[section];
    expect(entries.length).toBeGreaterThan(0);
    for (const entry of entries) {
      expect(entry).toMatch(/^[a-z_][a-z0-9_]*$/);
    }
    expect([...entries].sort()).toEqual([...entries]);
    expect(new Set(entries).size).toBe(entries.length);
  });

  it('has no overlapping names across catalog categories', () => {
    const owners = new Map<string, string>();
    for (const section of CATALOG_SECTIONS) {
      for (const entry of catalog[section]) {
        expect(owners.has(entry), `${entry} appears in ${owners.get(entry)} and ${section}`).toBe(
          false,
        );
        owners.set(entry, section);
      }
    }
  });
});

describe('FootballScript word classification', () => {
  it.each(catalogWordCases())('classifies catalog entry %s as %s', (word, expected) => {
    expect(tokens(word)).toEqual([[word, expected]]);
  });

  it.each([
    ['block', 'identifier'],
    ['use', 'identifier'],
    ['if_close', 'identifier'],
    ['for_player', 'identifier'],
    ['end_zone', 'identifier'],
    ['decision_maker', 'identifier'],
    ['ball_speed', 'identifier'],
    ['pass_to_me', 'identifier'],
    ['distance_x', 'identifier'],
  ] as const)(
    'does not misclassify keyword-prefixed identifier %s',
    (word, expected) => {
      expect(tokens(word)).toEqual([[word, expected]]);
    },
  );
});

describe('FootballScript literal tokenization', () => {
  it('classifies integers, floats, and booleans', () => {
    expect(tokens('42 0.5 15.25 true false')).toEqual([
      ['42', 'number'],
      ['0.5', 'number'],
      ['15.25', 'number'],
      ['true', 'bool'],
      ['false', 'bool'],
    ]);
  });

  it.each([
    ['"hello world"', '"hello world"'],
    ['"say \\"hi\\""', '"say \\"hi\\""'],
    ['"back\\\\slash"', '"back\\\\slash"'],
  ])('classifies the string literal %j as a single token', (source, expectedText) => {
    expect(tokens(source)).toEqual([[expectedText, 'string']]);
  });

  it('stops an unterminated string at end of line without bleeding into the next line', () => {
    expect(tokens('"abc\nlet x = 1')).toEqual([
      ['"abc', 'string'],
      ['let', 'keyword'],
      ['x', 'identifier'],
      ['=', 'operator'],
      ['1', 'number'],
    ]);
  });

  it.each([
    ['# let if "unterminated', [['# let if "unterminated', 'comment']]],
    [
      'let x = 1 # trailing "quoted" # keyword',
      [
        ['let', 'keyword'],
        ['x', 'identifier'],
        ['=', 'operator'],
        ['1', 'number'],
        ['# trailing "quoted" # keyword', 'comment'],
      ],
    ],
  ] as const)('classifies full-line and inline comments %j', (source, expected) => {
    expect(tokens(source)).toEqual(expected);
  });
});

describe('FootballScript grid cell tokenization', () => {
  it.each([
    'A1 Z40 M20 I27:R40',
  ])('classifies valid grid cells and ranges in %j', (source) => {
    expect(tokens(source)).toEqual([
      ['A1', 'gridCell'],
      ['Z40', 'gridCell'],
      ['M20', 'gridCell'],
      ['I27', 'gridCell'],
      [':', 'punctuation'],
      ['R40', 'gridCell'],
    ]);
  });

  it.each(['A0', 'A41', 'AA1', 'a1', 'A1_var', 'B99'])(
    'rejects invalid grid cell lookalike %s',
    (word) => {
      expect(tokens(word)).toEqual([[word, 'identifier']]);
    },
  );
});

describe('FootballScript operators and punctuation', () => {
  it('classifies operators, punctuation, and brackets', () => {
    expect(tokens('... == != <= >= = < > + - * : , ( ) [ ]')).toEqual([
      ['...', 'operator'],
      ['==', 'operator'],
      ['!=', 'operator'],
      ['<=', 'operator'],
      ['>=', 'operator'],
      ['=', 'operator'],
      ['<', 'operator'],
      ['>', 'operator'],
      ['+', 'operator'],
      ['-', 'operator'],
      ['*', 'operator'],
      [':', 'punctuation'],
      [',', 'punctuation'],
      ['(', 'bracket'],
      [')', 'bracket'],
      ['[', 'bracket'],
      [']', 'bracket'],
    ]);
  });
});

describe('FootballScript unrecognized characters', () => {
  it.each(['!', ';', '@', '/'])(
    'marks unrecognized character %s as unknown in the pure tokenizer',
    (char) => {
      expect(tokens(`x ${char} y`)).toEqual([
        ['x', 'identifier'],
        [char, 'unknown'],
        ['y', 'identifier'],
      ]);
    },
  );
});

describe('FootballScript realistic multi-line program', () => {
  const program = [
    'let press_distance = 20.5',
    'let block = press_distance',
    'let use = block',
    'if ball_position == A1 then',
    '  decision: pass_to teammate 7 because "open lane" # find runner',
    'else',
    '  decision: chase_ball because "recover"',
    'end if',
    'for teammate in teammates order by distance_to_ball asc where is_free(teammate) do',
    '  decision: run_to attack_position',
    'end for',
  ].join('\n');

  it('classifies every token category and preserves source offsets', () => {
    const result = tokenizeFootballScript(program);
    const pairs = result.map((token) => [token.text, token.tokenClass]);
    expect(pairs).toContainEqual(['let', 'keyword']);
    expect(pairs).toContainEqual(['press_distance', 'identifier']);
    expect(pairs).toContainEqual(['20.5', 'number']);
    expect(pairs).toContainEqual(['block', 'identifier']);
    expect(pairs).toContainEqual(['use', 'identifier']);
    expect(pairs).toContainEqual(['if', 'keyword']);
    expect(pairs).toContainEqual(['ball_position', 'global']);
    expect(pairs).toContainEqual(['==', 'operator']);
    expect(pairs).toContainEqual(['A1', 'gridCell']);
    expect(pairs).toContainEqual(['decision', 'keyword']);
    expect(pairs).toContainEqual(['pass_to', 'action']);
    expect(pairs).toContainEqual(['because', 'keyword']);
    expect(pairs).toContainEqual(['"open lane"', 'string']);
    expect(pairs).toContainEqual(['# find runner', 'comment']);
    expect(pairs).toContainEqual(['for', 'keyword']);
    expect(pairs).toContainEqual(['teammates', 'keyword']);
    expect(pairs).toContainEqual(['order', 'keyword']);
    expect(pairs).toContainEqual(['distance_to_ball', 'function']);
    expect(pairs).toContainEqual(['asc', 'keyword']);
    expect(pairs).toContainEqual(['where', 'keyword']);
    expect(pairs).toContainEqual(['is_free', 'function']);
    expect(pairs).toContainEqual(['(', 'bracket']);
    expect(pairs).toContainEqual(['attack_position', 'global']);

    for (const token of result) {
      expect(token.text).toBe(program.slice(token.from, token.to));
    }
    expect(result.some((token) => token.from < newlineOffset(program))).toBe(true);
    expect(result.some((token) => token.from > newlineOffset(program))).toBe(true);
  });
});

function newlineOffset(source: string): number {
  return source.indexOf('\n');
}
