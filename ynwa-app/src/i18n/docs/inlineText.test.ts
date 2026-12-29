import { describe, expect, it } from 'vitest';
import { parseInlineSegments } from './inlineText';
import { ruHelpDocs } from './ru';
import type { HelpBlock, HelpDocument } from './types';

function blockText(block: HelpBlock): string {
  switch (block.kind) {
    case 'heading':
    case 'paragraph':
      return block.text;
    case 'bullets':
      return block.items.join('\n');
    case 'entries':
      return block.items
        .map((item) => [item.signature, item.meta ?? '', item.description].join(' '))
        .join('\n');
    case 'code':
      return block.code;
  }
}

function documentText(document: HelpDocument): string {
  return [
    document.title,
    document.intro ?? '',
    ...document.groups.flatMap((group) => [
      group.title,
      group.intro ?? '',
      ...group.blocks.map(blockText),
    ]),
  ].join('\n');
}

describe('parseInlineSegments', () => {
  it.each<[string, string, Array<{ kind: 'text' | 'code' | 'strong'; text: string }>]>([
    ['empty string', '', []],
    ['plain text', 'просто текст', [{ kind: 'text', text: 'просто текст' }]],
    ['single code span', 'до `my_position` после', [
      { kind: 'text', text: 'до ' },
      { kind: 'code', text: 'my_position' },
      { kind: 'text', text: ' после' },
    ]],
    ['multiple code spans', '`a` и `b`', [
      { kind: 'code', text: 'a' },
      { kind: 'text', text: ' и ' },
      { kind: 'code', text: 'b' },
    ]],
    ['strong span', 'это **важно** да', [
      { kind: 'text', text: 'это ' },
      { kind: 'strong', text: 'важно' },
      { kind: 'text', text: ' да' },
    ]],
    ['mixed code and bold', '**жирный** и `код`', [
      { kind: 'strong', text: 'жирный' },
      { kind: 'text', text: ' и ' },
      { kind: 'code', text: 'код' },
    ]],
    ['unclosed code delimiter', 'до `без конца', [
      { kind: 'text', text: 'до `без конца' },
    ]],
    ['unclosed strong delimiter', 'до **без конца', [
      { kind: 'text', text: 'до **без конца' },
    ]],
  ])('parses %s', (_label, input, expected) => {
    expect(parseInlineSegments(input)).toEqual(expected);
  });
});

describe('ruHelpDocs structural completeness', () => {
  it('contains both documents in exact order with expected titles and non-empty structure', () => {
    expect(ruHelpDocs.map((document) => document.id)).toEqual([
      'stdlib',
      'language',
    ]);
    expect(ruHelpDocs.map((document) => document.title)).toEqual([
      'Справка::Библиотека',
      'Справка::FootballScript',
    ]);

    for (const document of ruHelpDocs) {
      expect(document.groups.length).toBeGreaterThan(0);
      for (const group of document.groups) {
        expect(group.title.trim()).not.toBe('');
        expect(group.blocks.length).toBeGreaterThan(0);
        for (const block of group.blocks) {
          switch (block.kind) {
            case 'heading':
            case 'paragraph':
              expect(block.text.trim()).not.toBe('');
              break;
            case 'bullets':
              expect(block.items.length).toBeGreaterThan(0);
              for (const item of block.items) {
                expect(item.trim()).not.toBe('');
              }
              break;
            case 'entries':
              expect(block.items.length).toBeGreaterThan(0);
              for (const item of block.items) {
                expect(item.signature.trim()).not.toBe('');
                expect(item.description.trim()).not.toBe('');
              }
              break;
            case 'code':
              expect(block.code.trim()).not.toBe('');
              break;
          }
        }
      }
    }
  });

  it('orders stdlib groups with built-in functions and decision actions first', () => {
    expect(ruHelpDocs[0].groups.map((group) => group.title)).toEqual([
      'Встроенные функции',
      'Действия (`decision:`)',
      'Глобальные переменные',
      'Ключи сортировки в цикле (`order by`)',
    ]);
  });

  it('does not repeat return types in built-in function entries', () => {
    const functionsGroup = ruHelpDocs[0].groups.find(
      (group) => group.title === 'Встроенные функции',
    );
    expect(functionsGroup).toBeDefined();
    const entries = functionsGroup!.blocks.flatMap((block) =>
      block.kind === 'entries' ? block.items : [],
    );
    expect(entries.length).toBe(13);
    for (const entry of entries) {
      expect(entry.meta).toBeUndefined();
      expect(entry.description).not.toContain('Возвращает');
    }
  });

  it.each([
    'my_position',
    'ball_position',
    'basic_position',
    'attack_position',
    'defence_position',
    'own_penalty_area',
    'opponent_penalty_area',
    'own_half',
    'opponent_half',
    'left_half',
    'right_half',
    'is_corner',
    'is_throw_in',
    'is_goal_kick',
    'is_kick_off',
  ])('stdlib document documents global %s', (identifier) => {
    expect(documentText(ruHelpDocs[0])).toContain(identifier);
  });

  it.each([
    'distance',
    'is_ahead',
    'is_behind',
    'is_left',
    'is_right',
    'is_free',
    'count_teammates_around',
    'count_opponents_around',
    'is_among_closest_to_ball',
    'position_ahead',
    'position_behind',
    'position_left',
    'position_right',
  ])('stdlib document documents built-in function %s', (identifier) => {
    expect(documentText(ruHelpDocs[0])).toContain(identifier);
  });

  it.each([
    'stop',
    'chase_ball',
    'shoot_to_goal',
    'default_set_piece_kick',
    'default_goalkeeper_cover_position',
    'default_goalkeeper_with_ball',
    'run_to',
    'kick_to',
    'pass_to',
  ])('stdlib document documents decision action %s', (identifier) => {
    expect(documentText(ruHelpDocs[0])).toContain(identifier);
  });

  it.each([
    'distance_to_me',
    'distance_to_ball',
    'distance_to_opponent_goal',
    'distance_to_own_goal',
  ])('stdlib document documents order by key %s', (identifier) => {
    expect(documentText(ruHelpDocs[0])).toContain(identifier);
  });

  it.each([
    'Комментарии',
    'Литералы',
    'Переменные',
    'Операторы',
    'Функции',
    'if',
    'for',
    'decision:',
  ])('language document documents section or keyword %s', (section) => {
    expect(documentText(ruHelpDocs[1])).toContain(section);
  });

  it.each(['or', 'and', 'not', '==', '!=', '<=', '>=', 'in', '+', '-', '*'])(
    'language document documents operator %s',
    (operator) => {
      expect(documentText(ruHelpDocs[1])).toContain(operator);
    },
  );

  it('language document includes code examples for variables, functions, loops, and decisions without block or use', () => {
    const codeBlocks = ruHelpDocs[1].groups.flatMap((group) =>
      group.blocks.filter((block) => block.kind === 'code'),
    );
    expect(codeBlocks.length).toBeGreaterThanOrEqual(6);
    const allCode = codeBlocks
      .filter((block) => block.kind === 'code')
      .map((block) => block.code)
      .join('\n');
    expect(allCode).toContain('let ');
    expect(allCode).toContain('set ');
    expect(allCode).toContain('distance(');
    expect(allCode).toContain('if ');
    expect(allCode).toContain('for ');
    expect(allCode).toContain('decision:');
    expect(allCode).not.toMatch(/\b(block|use)\b/);
    expect(documentText(ruHelpDocs[1])).not.toMatch(/\b(block|use)\b/);
  });
});
