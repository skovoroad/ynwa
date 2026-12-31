import { describe, expect, it } from 'vitest';
import type { Task, TaskTemplate } from '../api/types';
import type { HandlerId, TeamDetails } from '../api/types';
import {
  HANDLERS,
  applyTemplateSelection,
  countTemplateUsages,
  expandTemplateSource,
  extractParams,
  filterTemplatesForModal,
  findTemplate,
  getTaskPreview,
  parseDescription,
  parseDescriptionLines,
  resolveParamValue,
  sortTemplatesByName,
  updateTaskParam,
  upsertTemplate,
  validateTemplateName,
  type DescriptionPart,
} from './tasksModel';

const text = (value: string): DescriptionPart => ({ kind: 'text', text: value });
const param = (name: string, defaultValue: string): DescriptionPart => ({
  kind: 'param',
  name,
  defaultValue,
});
const ref = (name: string): DescriptionPart => ({ kind: 'ref', name });

function template(
  id: string,
  group: TaskTemplate['group'],
  description: string,
  code: string,
): TaskTemplate {
  return {
    id,
    name: `Template ${id}`,
    group,
    description,
    code,
  };
}

describe('parseDescription', () => {
  it('parses empty and plain text descriptions', () => {
    expect(parseDescription('')).toEqual([]);
    expect(parseDescription('Press the nearest opponent.')).toEqual([
      text('Press the nearest opponent.'),
    ]);
  });

  it('preserves Cyrillic text around placeholders', () => {
    expect(
      parseDescription(
        'Если ты среди {let press_count = 3} ближайших - {press_count}\nОтбор.',
      ),
    ).toEqual([
      text('Если ты среди '),
      param('press_count', '3'),
      text(' ближайших - '),
      ref('press_count'),
      text('\nОтбор.'),
    ]);
  });

  it.each<[string, string, string]>([
    ['{let press_count = 3}', 'press_count', '3'],
    ['{let zone = region A1:B2}', 'zone', 'region A1:B2'],
    ['{let targets = teammates[...]}', 'targets', 'teammates[...]'],
    ['{let targets = teammates[9, 10]}', 'targets', 'teammates[9, 10]'],
    ['{let\tcount\t=\t7}', 'count', '7'],
    ['{  let padded =  value  }', 'padded', 'value'],
    ['{let predicate = a == b}', 'predicate', 'a == b'],
    ['{let x = }', 'x', ''],
  ])('parses parameter declaration %s', (source, name, defaultValue) => {
    expect(parseDescription(source)).toEqual([param(name, defaultValue)]);
  });

  it('parses adjacent and boundary placeholders without empty text', () => {
    expect(parseDescription('{let a = 1}{let b = 2}')).toEqual([
      param('a', '1'),
      param('b', '2'),
    ]);
    expect(parseDescription('{let a = 1}tail')).toEqual([
      param('a', '1'),
      text('tail'),
    ]);
    expect(parseDescription('head{let a = 1}')).toEqual([
      text('head'),
      param('a', '1'),
    ]);
  });

  it.each<[string, string]>([
    ['{letter}', 'letter'],
    ['{let_x = 1}', 'let_x = 1'],
    ['{let 123 = 5}', 'let 123 = 5'],
    ['{let x}', 'let x'],
    ['{let = 5}', 'let = 5'],
  ])('treats near-miss %s as a reference', (source, expectedName) => {
    expect(parseDescription(source)).toEqual([ref(expectedName)]);
  });

  it('parses references and unknown placeholders', () => {
    expect(parseDescription('{press_count} then {other} and {press_count}')).toEqual([
      ref('press_count'),
      text(' then '),
      ref('other'),
      text(' and '),
      ref('press_count'),
    ]);
  });

  it('keeps duplicate parameter declarations', () => {
    expect(parseDescription('{let x = 1} and {let x = 2}')).toEqual([
      param('x', '1'),
      text(' and '),
      param('x', '2'),
    ]);
  });

  it('keeps empty and whitespace braces as text', () => {
    expect(parseDescription('{}')).toEqual([text('{}')]);
    expect(parseDescription('{   }')).toEqual([text('{   }')]);
    expect(parseDescription('a{}b{ \t }c')).toEqual([text('a{}b{ \t }c')]);
  });

  it('keeps stray and unclosed braces as text', () => {
    expect(parseDescription('stray } brace')).toEqual([text('stray } brace')]);
    expect(parseDescription('unclosed { brace')).toEqual([text('unclosed { brace')]);
    expect(parseDescription('}')).toEqual([text('}')]);
    expect(parseDescription('{')).toEqual([text('{')]);
  });

  it('restarts at a newer brace before a closing brace', () => {
    expect(parseDescription('start { broken {let x = 1} end')).toEqual([
      text('start { broken '),
      param('x', '1'),
      text(' end'),
    ]);
  });
});

describe('extractParams', () => {
  it('extracts parameters in declaration order, skipping refs and duplicates kept', () => {
    const description =
      'Use {let press_count = 3}, {other}, and {let targets = teammates[9, 10]} again {press_count}.';
    expect(extractParams(description)).toEqual([
      { name: 'press_count', defaultValue: '3' },
      { name: 'targets', defaultValue: 'teammates[9, 10]' },
    ]);
    expect(extractParams('{let x = 1} {let x = 2}')).toEqual([
      { name: 'x', defaultValue: '1' },
      { name: 'x', defaultValue: '2' },
    ]);
    expect(extractParams('No placeholders here.')).toEqual([]);
  });
});

describe('resolveParamValue', () => {
  it.each<[Record<string, string>, string, string, string]>([
    [{ press_count: '5' }, 'press_count', '3', '5'],
    [{}, 'press_count', '3', '3'],
    [{ press_count: '' }, 'press_count', '3', ''],
    [{ other: '9' }, 'press_count', '3', '3'],
  ])('resolves %j for %s', (params, name, defaultValue, expected) => {
    expect(resolveParamValue(params, name, defaultValue)).toBe(expected);
  });
});

describe('expandTemplateSource', () => {
  const tmpl = template(
    'press',
    'play',
    'Press within {let press_count = 3} and {let zone = region A1:B2} for {press_count}.',
    'decision: chase_ball',
  );

  it('uses defaults when params are empty', () => {
    expect(expandTemplateSource(tmpl, {})).toBe(
      'let press_count = 3\nlet zone = region A1:B2\ndecision: chase_ball',
    );
  });

  it('applies overrides, preserves empty overrides, and ignores extra keys', () => {
    expect(
      expandTemplateSource(tmpl, {
        press_count: '5',
        unused_extra: '99',
      }),
    ).toBe(
      'let press_count = 5\nlet zone = region A1:B2\ndecision: chase_ball',
    );
    expect(expandTemplateSource(tmpl, { press_count: '' })).toContain(
      'let press_count = \n',
    );
  });

  it('returns only code when the template has no parameters', () => {
    const plain = template('plain', 'play', 'Just run.', 'decision: run_to attack_position');
    expect(expandTemplateSource(plain, { unused: '1' })).toBe(
      'decision: run_to attack_position',
    );
  });

  it('keeps the generated prefix when code is empty', () => {
    const emptyCode = template('prefix', 'play', '{let press_count = 3}', '');
    expect(expandTemplateSource(emptyCode, {})).toBe('let press_count = 3\n');
  });
});

describe('filterTemplatesForModal', () => {
  const templates = [
    template('press', 'play', '', ''),
    template('run', 'play', '', ''),
    template('kick', 'setpiece', '', ''),
  ];

  it.each<[TaskTemplate['group'] | 'all', string[]]>([
    ['play', ['press', 'run']],
    ['setpiece', ['kick']],
    ['all', ['kick', 'press', 'run']],
  ])('filters by %s in alphabetical name order', (filter, expectedIds) => {
    expect(
      filterTemplatesForModal(templates, filter).map((item) => item.id),
    ).toEqual(expectedIds);
  });

  it.each<[TaskTemplate['group'] | 'all', string[]]>([
    ['play', ['kick', 'press', 'run']],
    ['setpiece', ['kick']],
    ['all', ['kick', 'press', 'run']],
  ])(
    'always keeps the current set-piece template visible under %s filter',
    (filter, expectedIds) => {
      expect(
        filterTemplatesForModal(templates, filter, 'kick').map(
          (item) => item.id,
        ),
      ).toEqual(expectedIds);
    },
  );

  it('keeps a current play template visible under the setpiece filter without duplicates', () => {
    expect(
      filterTemplatesForModal(templates, 'setpiece', 'press').map(
        (item) => item.id,
      ),
    ).toEqual(['kick', 'press']);
  });

  it('does not duplicate a current template that already matches the filter', () => {
    expect(
      filterTemplatesForModal(templates, 'play', 'press').map((item) => item.id),
    ).toEqual(['press', 'run']);
  });
});

describe('applyTemplateSelection', () => {
  const templated: Task = {
    kind: 'template',
    template_id: 'press',
    params: { press_count: '5' },
  };

  it('preserves params and returns the same task when re-selecting the current template', () => {
    expect(applyTemplateSelection(templated, 'press')).toBe(templated);
  });

  it('resets params when switching to a different template', () => {
    expect(applyTemplateSelection(templated, 'run')).toEqual({
      kind: 'template',
      template_id: 'run',
      params: {},
    });
  });

  it('switches from inline code to template with empty params', () => {
    const code: Task = { kind: 'code', code: 'decision: stop' };
    expect(applyTemplateSelection(code, 'press')).toEqual({
      kind: 'template',
      template_id: 'press',
      params: {},
    });
  });
});

describe('task preview and lookup helpers', () => {
  const templates = [template('press', 'play', '', '')];

  it('finds templates and previews template names', () => {
    expect(findTemplate(templates, 'press')?.name).toBe('Template press');
    expect(
      getTaskPreview(
        { kind: 'template', template_id: 'press', params: {} },
        templates,
        { missingTemplate: (id) => `missing ${id}`, codePrefix: '[Код]', empty: '(пусто)' },
      ),
    ).toBe('Template press');
  });

  it('previews missing-template fallback and hidden template ids are absent', () => {
    expect(
      getTaskPreview(
        { kind: 'template', template_id: 'ghost', params: {} },
        templates,
        { missingTemplate: (id) => `missing ${id}`, codePrefix: '[Код]', empty: '(пусто)' },
      ),
    ).toBe('missing ghost');
    expect(findTemplate(templates, 'ghost')).toBeUndefined();
  });

  it('previews inline code with the first non-empty line or empty fallback', () => {
    const labels = {
      missingTemplate: (id: string) => `missing ${id}`,
      codePrefix: '[Код]',
      empty: '(пусто)',
    };
    expect(
      getTaskPreview(
        { kind: 'code', code: '\n  \n  decision: stop  \nnext' },
        templates,
        labels,
      ),
    ).toBe('[Код] decision: stop');
    expect(
      getTaskPreview({ kind: 'code', code: '   \n' }, templates, labels),
    ).toBe('[Код] (пусто)');
  });

  it('updates a param only on template tasks', () => {
    const updated = updateTaskParam(
      { kind: 'template', template_id: 'press', params: {} },
      'press_count',
      '7',
    );
    expect(updated).toEqual({
      kind: 'template',
      template_id: 'press',
      params: { press_count: '7' },
    });
    const code: Task = { kind: 'code', code: 'decision: stop' };
    expect(updateTaskParam(code, 'press_count', '7')).toBe(code);
  });
});

describe('parseDescriptionLines', () => {
  it('splits a multiline description into ordered lines while keeping params and refs inline', () => {
    const description =
      '\n' +
      'Если мяч ближе {let catch_distance = 10} метров - лови.\n' +
      'Смещайся в {let left_zone = region M1:M2}, если мяч на левой половине поля.\n' +
      'Смещайся в {let right_zone = region N1:N2}, если мяч на правой половине поля.\n';
    expect(parseDescriptionLines(description)).toEqual([
      [
        text('Если мяч ближе '),
        param('catch_distance', '10'),
        text(' метров - лови.'),
      ],
      [
        text('Смещайся в '),
        param('left_zone', 'region M1:M2'),
        text(', если мяч на левой половине поля.'),
      ],
      [
        text('Смещайся в '),
        param('right_zone', 'region N1:N2'),
        text(', если мяч на правой половине поля.'),
      ],
    ]);
  });

  it('trims outer blank lines and returns no lines for empty descriptions', () => {
    expect(parseDescriptionLines('')).toEqual([]);
    expect(parseDescriptionLines('  \n\n  ')).toEqual([]);
    expect(parseDescriptionLines('Первая строка\n\nВторая строка')).toEqual([
      [text('Первая строка')],
      [text('Вторая строка')],
    ]);
  });

  it('keeps parameter declarations and references on the same line as their text', () => {
    expect(
      parseDescriptionLines(
        'Первая {let a = 1} и {a}.\nВторая {let b = 2}.',
      ),
    ).toEqual([
      [text('Первая '), param('a', '1'), text(' и '), ref('a'), text('.')],
      [text('Вторая '), param('b', '2'), text('.')],
    ]);
  });
});

describe('sortTemplatesByName', () => {
  const named = (id: string, name: string): TaskTemplate => ({
    id,
    name,
    group: 'play',
    description: '',
    code: '',
  });

  it('sorts Russian names alphabetically with Ё before Е', () => {
    const templates = [
      named('ya', 'Яблоко'),
      named('el', 'Ель'),
      named('al', 'Альфа'),
      named('yo', 'Ёлка'),
    ];

    expect(sortTemplatesByName(templates).map((item) => item.name)).toEqual([
      'Альфа',
      'Ёлка',
      'Ель',
      'Яблоко',
    ]);
    expect(templates.map((item) => item.name)).toEqual([
      'Яблоко',
      'Ель',
      'Альфа',
      'Ёлка',
    ]);
  });

  it('breaks equal-name ties by id and returns a fresh array', () => {
    const templates = [
      named('b', 'Same'),
      named('a', 'Same'),
      named('c', 'Another'),
    ];

    const sorted = sortTemplatesByName(templates);
    expect(sorted).not.toBe(templates);
    expect(sorted.map((item) => item.id)).toEqual(['c', 'a', 'b']);
  });
});

describe('countTemplateUsages', () => {
  function playerTeam(templateFor: (playerNumber: number, handler: HandlerId) => string): TeamDetails {
    const players = Array.from({ length: 11 }, (_, index) => {
      const number = index + 1;
      const tasks = Object.fromEntries(
        HANDLERS.map((handler) => [
          handler.id,
          {
            kind: 'template' as const,
            template_id: templateFor(number, handler.id),
            params: {},
          },
        ]),
      );
      return {
        number,
        name: `Player ${number}`,
        static_attributes: {
          reaction_rate: 50,
          speed_rate: 50,
          tackle_rate: 50,
          shot_power: 50,
          shot_accuracy: 50,
        },
        play_positions: {},
        set_piece_positions: {},
        tasks,
      };
    });
    return {
      team_id: 'arsenal',
      display_name: 'Arsenal',
      skill_budget: null,
      players,
    } as unknown as TeamDetails;
  }

  it('counts usages across all 11x7 player slots', () => {
    const team = playerTeam(() => 'used');
    expect(countTemplateUsages(team, 'used')).toBe(77);
  });

  it('returns zero for an unused template', () => {
    const team = playerTeam(() => 'used');
    expect(countTemplateUsages(team, 'other')).toBe(0);
  });

  it('counts only the matching template across players and handlers', () => {
    const team = playerTeam((playerNumber, handler) =>
      handler === 'i_have_set_piece' && playerNumber <= 5
        ? 'other'
        : 'used',
    );
    expect(countTemplateUsages(team, 'other')).toBe(5);
  });

  it('ignores inline code slots and players outside the given team', () => {
    const team = playerTeam(() => 'used');
    team.players[0].tasks.i_have_ball = { kind: 'code', code: 'decision: stop' };
    expect(countTemplateUsages(team, 'used')).toBe(76);
  });
});

describe('validateTemplateName', () => {
  const templates = [
    { ...template('press', 'play', '', ''), name: 'Press' },
    { ...template('beta', 'play', '', ''), name: 'Бета' },
    { ...template('alpha', 'play', '', ''), name: 'Alpha' },
  ];

  it.each<[string, 'blank' | null]>([
    ['', 'blank'],
    ['   ', 'blank'],
    ['\t\n', 'blank'],
  ])('rejects blank name %j', (name, expected) => {
    expect(validateTemplateName(name, templates)).toBe(expected);
  });

  it.each<[string, 'duplicate' | null, string | undefined]>([
    ['press', 'duplicate', undefined],
    ['  PRESS  ', 'duplicate', undefined],
    ['бета', 'duplicate', undefined],
    ['БЕТА', 'duplicate', undefined],
    ['alpha', 'duplicate', undefined],
    ['  Unique  ', null, undefined],
    ['PRESS', null, 'press'],
    ['бета', null, 'beta'],
  ])('validates %j with editingId %j as %j', (name, expected, editingId) => {
    expect(validateTemplateName(name, templates, editingId)).toBe(expected);
  });

  it('does not exclude a different template with the same name on edit', () => {
    expect(validateTemplateName('Бета', templates, 'press')).toBe('duplicate');
  });
});

describe('upsertTemplate', () => {
  const first = { ...template('first', 'play', '', ''), name: 'First' };
  const second = { ...template('second', 'play', '', ''), name: 'Second' };

  it('appends a new template and returns a fresh array', () => {
    const templates = [first];
    const created = { ...template('created', 'setpiece', '', ''), name: 'Created' };
    const result = upsertTemplate(templates, created);

    expect(result).not.toBe(templates);
    expect(result).toEqual([first, created]);
    expect(templates).toEqual([first]);
  });

  it('replaces an existing template in place', () => {
    const templates = [first, second];
    const updated = { ...second, name: 'Updated', group: 'setpiece' as const };
    const result = upsertTemplate(templates, updated);

    expect(result).not.toBe(templates);
    expect(result).toEqual([first, updated]);
    expect(templates).toEqual([first, second]);
  });
});
