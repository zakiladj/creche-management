import type { ChildApiError } from "../types/child";

/**
 * Extracts a clean, French, user-safe message from a Tauri command
 * rejection. The backend only ever rejects with an `AppError`-shaped value
 * (`{ kind, message }`) — never a raw Rust panic or `rusqlite::Error` — but
 * this still falls back to a generic message for anything unexpected
 * (e.g. the IPC call itself failing).
 */
export function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ChildApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}
