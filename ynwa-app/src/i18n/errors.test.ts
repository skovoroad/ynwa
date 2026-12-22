import { describe, expect, it } from 'vitest';
import type { ApiErrorCode } from '../api/types';
import { formatApiError, type ApiErrorMessages } from './errors';

const dictionary: ApiErrorMessages = {
  STORAGE_ERROR: 'storage failed',
  SIMULATION_ERROR: 'simulation failed',
  NOT_IMPLEMENTED: 'not implemented',
  unknown: 'unknown failure',
};

const knownCodes: Array<[ApiErrorCode, string]> = [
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
});
