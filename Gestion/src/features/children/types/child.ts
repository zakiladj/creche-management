/**
 * Types mirroring the Rust backend exactly (see src-tauri/src/models/child.rs
 * and src-tauri/src/services/child_service.rs). Field names are snake_case
 * on purpose: the Rust structs have no `#[serde(rename_all = "camelCase")]`,
 * so the JSON crossing the IPC boundary keeps the Rust field names as-is.
 */

export type Gender = "MALE" | "FEMALE";

export type ChildStatus = "ACTIVE" | "INACTIVE" | "ARCHIVED";

export interface Child {
  id: number;
  registration_number: string;
  first_name: string;
  last_name: string;
  /** ISO-8601 date (YYYY-MM-DD). */
  date_of_birth: string;
  gender: Gender;
  place_of_birth: string | null;
  /** ISO-8601 date (YYYY-MM-DD). */
  enrollment_date: string;
  group_name: string | null;
  status: ChildStatus;
  photo_path: string | null;
  notes: string | null;
  primary_phone: string | null;
  /** Sensitive: never render in the children table, dashboard, or logs. */
  allergies: string | null;
  /** Sensitive: never render in the children table, dashboard, or logs. */
  medical_notes: string | null;
  /**
   * Path *relative* to the app-local data directory — never rendered as-is
   * in the UI (it is an internal detail, not something to display). Use
   * `medical_certificate_name` for display, and `openChildMedicalCertificate`
   * to open the file.
   */
  medical_certificate_path: string | null;
  /** The original file name only (safe to display), e.g. "certificat-medical.pdf". */
  medical_certificate_name: string | null;
  /** RFC3339 UTC timestamp. */
  created_at: string;
  /** RFC3339 UTC timestamp. */
  updated_at: string;
  /**
   * The `Class` (see `@/features/classes/types/class`) this child
   * currently belongs to, or `null` — "Aucune classe affectée" is a
   * normal, expected state, not an error (Phase 10.3).
   */
  class_id: number | null;
}

/** Generic paginated result, matching `PagedResult<T>` in models/mod.rs. */
export interface PagedResult<T> {
  items: T[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

/**
 * Sort fields accepted by the backend whitelist
 * (see ALLOWED_SORT_COLUMNS in child_repository.rs). Sending anything else
 * is rejected by the service layer.
 */
export type ChildSortField =
  | "first_name"
  | "last_name"
  | "date_of_birth"
  | "enrollment_date"
  | "registration_number"
  | "created_at";

export type SortDirection = "asc" | "desc";

/** Matches `ListChildrenInput` in child_service.rs. */
export interface ChildrenListParams {
  page?: number;
  page_size?: number;
  search?: string;
  status?: ChildStatus;
  group_name?: string;
  sort_by?: ChildSortField;
  sort_direction?: SortDirection;
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface ChildApiError {
  kind: "Validation" | "NotFound" | "Database";
  message: string;
}

/**
 * Matches `CreateChildInput` in child_service.rs exactly.
 * `registration_number`/`id`/`created_at`/`updated_at`/`photo_path` are
 * deliberately absent — the backend generates or owns all of them.
 */
export interface CreateChildInput {
  first_name: string;
  last_name: string;
  date_of_birth: string;
  gender: Gender;
  place_of_birth?: string;
  enrollment_date: string;
  group_name?: string;
  status?: ChildStatus;
  notes?: string;
  primary_phone?: string;
  allergies?: string;
  medical_notes?: string;
  /** The class to assign this child to on creation, if any (Phase 10.3) — rejected if that class is full. */
  class_id?: number;
}

/**
 * Matches `UpdateChildInput` in child_service.rs exactly. Mirrors
 * `CreateChildInput` minus `id`/`registration_number`/`created_at` — none
 * of which are editable — and `status` is required (not optional) here,
 * matching the Rust struct.
 */
export interface UpdateChildInput {
  first_name: string;
  last_name: string;
  date_of_birth: string;
  gender: Gender;
  place_of_birth?: string;
  enrollment_date: string;
  group_name?: string;
  status: ChildStatus;
  notes?: string;
  primary_phone?: string;
  allergies?: string;
  medical_notes?: string;
  /**
   * The class this child should belong to, or `undefined` to clear the
   * assignment (Phase 10.3). Capacity is only re-checked when this is a
   * genuine change from the child's current class — see
   * `child_service::update_child`'s own doc comment.
   */
  class_id?: number;
}
