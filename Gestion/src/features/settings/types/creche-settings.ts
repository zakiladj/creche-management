/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/creche_settings.rs and
 * src-tauri/src/services/creche_settings_service.rs). Field names are
 * snake_case on purpose: the Rust structs have no
 * `#[serde(rename_all = "camelCase")]`, so the JSON crossing the IPC
 * boundary keeps the Rust field names as-is — same convention as
 * every other feature's own `types/*.ts`.
 *
 * A genuine singleton (Phase 10.5) — there is no list, no "new" input,
 * no id-based lookup from the frontend's point of view. `CrecheSettings`
 * itself still carries an `id` (always `1`, mirroring the backend's own
 * `SETTINGS_ID`) purely because every other model in this project does;
 * nothing on the frontend ever reads or sends it.
 */

export interface CrecheSettings {
  id: number;
  name: string;
  /**
   * Absolute path on disk — never rendered as-is in the UI (an
   * internal detail, not something to display). Use
   * `getCrecheLogoPreview`/`useCrecheLogoPreview` for a displayable
   * base64 preview instead, the same convention `employees.photo_path`
   * already established.
   */
  logo_path: string | null;
  address: string | null;
  phone: string | null;
  secondary_phone: string | null;
  email: string | null;
  registration_number: string | null;
  director_name: string | null;
  description: string | null;
  /** RFC3339 UTC timestamp. */
  created_at: string;
  /** RFC3339 UTC timestamp. */
  updated_at: string;
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface CrecheSettingsApiError {
  kind: "Validation" | "NotFound" | "Database";
  message: string;
}

/**
 * Matches `SaveCrecheSettingsInput` in creche_settings_service.rs
 * exactly. Deliberately has no `logo_path` field — that is only ever
 * set via `importCrecheLogo`, after a file has actually been copied to
 * disk. Used for both the very first save and every subsequent edit —
 * this singleton has no meaningful create-vs-update distinction, unlike
 * every other entity in this project.
 */
export interface SaveCrecheSettingsInput {
  name: string;
  address?: string;
  phone?: string;
  secondary_phone?: string;
  email?: string;
  registration_number?: string;
  director_name?: string;
  description?: string;
}
