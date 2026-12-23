import { describe, expect, it } from 'vitest';
import type { ApiErrorCode } from '../api/types';
import { formatApiError, type ApiErrorMessages } from './errors';
import { ru } from './ru';

const dictionary: ApiErrorMessages = {
  INVALID_INPUT: 'invalid input',
  STORAGE_ERROR: 'storage failed',
  SIMULATION_ERROR: 'simulation failed',
  NOT_IMPLEMENTED: 'not implemented',
  unknown: 'unknown failure',
};

const knownCodes: Array<[ApiErrorCode, string]> = [
  ['INVALID_INPUT', 'invalid input'],
  ['STORAGE_ERROR', 'storage failed'],
  ['SIMULATION_ERROR', 'simulation failed'],
  ['NOT_IMPLEMENTED', 'not implemented'],
];

describe('formatApiError', () => {
  it.each(knownCodes)(
    'maps the %s API error code to its dictionary message',
    (code, expected) => {
      expect(formatApiError({ code, message: 'backend detail' }, dictionary)).toBe(
        expected,
      );
    },
  );

  it.each<[string, unknown]>([
    ['an unrecognized API error code', { code: 'SOMETHING_NEW', message: 'detail' }],
    ['a plain Error instance', new Error('transport crashed')],
    ['a string rejection', 'boom'],
    ['null', null],
    ['undefined', undefined],
  ])('falls back to the unknown message for %s', (_label, error) => {
    expect(formatApiError(error, dictionary)).toBe('unknown failure');
  });

  it.each([
    ['matchSetup', ru.matchSetup.errors],
    ['teamSelect', ru.teamSelect.errors],
    ['match', ru.match.errors],
  ] as const)(
    'localizes INVALID_INPUT in the %s dictionary',
    (_name, ruDictionary) => {
      const localized = (ruDictionary as Record<string, string>).INVALID_INPUT;

      expect(localized).toBeTruthy();
      expect(localized).not.toBe(ruDictionary.unknown);
      expect(
        formatApiError({ code: 'INVALID_INPUT', message: 'detail' }, ruDictionary),
      ).toBe(localized);
    },
  );
});

describe('editor API error dictionaries', () => {
  const dictionaries = [
    ['loadErrors', ru.editor.loadErrors],
    ['checkErrors', ru.editor.checkErrors],
    ['saveErrors', ru.editor.saveErrors],
  ] as const;

  const codes: ApiErrorCode[] = [
    'INVALID_INPUT',
    'STORAGE_ERROR',
    'SIMULATION_ERROR',
    'NOT_IMPLEMENTED',
  ];

  it.each(dictionaries)(
    'localizes every known API error code and falls back to unknown for %s',
    (_name, dictionary) => {
      expect(dictionary.unknown).toBeTruthy();

      for (const code of codes) {
        const localized = dictionary[code];

        expect(localized).toBeTruthy();
        expect(localized).not.toBe(dictionary.unknown);
        expect(
          formatApiError({ code, message: 'backend detail' }, dictionary),
        ).toBe(localized);
      }

      expect(
        formatApiError({ code: 'SOMETHING_NEW', message: 'detail' }, dictionary),
      ).toBe(dictionary.unknown);
      expect(formatApiError(new Error('transport failed'), dictionary)).toBe(
        dictionary.unknown,
      );
    },
  );
});
