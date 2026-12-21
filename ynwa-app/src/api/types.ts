// Manual Rust <-> TypeScript contract boundary: `ynwa-app/src-tauri/src/dto.rs` mirrors
// these types and error codes by hand. Consider cross-language codegen (`ts-rs` or
// `tauri-specta`) once the IPC surface grows.

export interface TeamSummary {
  team_id: string;
  display_name: string;
}

export type ApiErrorCode = 'STORAGE_ERROR' | 'NOT_IMPLEMENTED';

export interface ApiError {
  code: string;
  message: string;
}

export function isApiError(error: unknown): error is ApiError {
  return (
    typeof error === 'object' &&
    error !== null &&
    'code' in error &&
    typeof error.code === 'string' &&
    'message' in error &&
    typeof error.message === 'string'
  );
}
