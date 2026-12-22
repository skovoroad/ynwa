import { isApiError, type ApiErrorCode } from '../api/types';

export type ApiErrorMessages = Record<ApiErrorCode, string> & {
  unknown: string;
};

export function formatApiError(
  error: unknown,
  dictionary: ApiErrorMessages,
): string {
  if (
    isApiError(error) &&
    Object.prototype.hasOwnProperty.call(dictionary, error.code)
  ) {
    return dictionary[error.code as ApiErrorCode];
  }
  return dictionary.unknown;
}
