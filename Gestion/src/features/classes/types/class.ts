/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/class.rs and
 * src-tauri/src/services/class_service.rs). Field names are snake_case
 * on purpose: the Rust structs have no
 * `#[serde(rename_all = "camelCase")]`, so the JSON crossing the IPC
 * boundary keeps the Rust field names as-is — same convention as
 * `types/employee.ts`.
 */

export interface Class {
  id: number;
  teacher_id: number;
  name: string;
  /** Free text (e.g. "Petite section", "TAHDIRI") — not a closed enum, same as `child_parents.relation`. */
  level: string;
  capacity: number;
  description: string | null;
  school_year: string;
  /** No user/auth system exists yet — always `null` today. */
  created_by: string | null;
  /** No user/auth system exists yet — always `null` today. */
  updated_by: string | null;
  /** RFC3339 UTC timestamp. */
  created_at: string;
  /** RFC3339 UTC timestamp. */
  updated_at: string;
}

/**
 * A `Class` plus its computed capacity statistics — matches
 * `models::class::ClassWithStats`'s `#[serde(flatten)]` shape (every
 * `Class` field at the top level, plus these two). Never stored;
 * `children_count` is always `0` today since there is no child↔class
 * assignment mechanism yet (explicitly out of scope for Phase 10.2).
 */
export interface ClassWithStats extends Class {
  children_count: number;
  available_places: number;
}

/** Generic paginated result, matching `PagedResult<T>` in models/mod.rs — kept self-contained per feature, same as `types/employee.ts`/`types/parent.ts`. */
export interface PagedResult<T> {
  items: T[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

/** Sort fields accepted by the backend whitelist (see `ALLOWED_SORT_COLUMNS` in `class_repository.rs`). */
export type ClassSortField = "name" | "level" | "capacity" | "school_year" | "created_at";

export type SortDirection = "asc" | "desc";

/** Matches `ListClassesInput` in class_service.rs. */
export interface ClassesListParams {
  page?: number;
  page_size?: number;
  search?: string;
  sort_by?: ClassSortField;
  sort_direction?: SortDirection;
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface ClassApiError {
  kind: "Validation" | "NotFound" | "Database";
  message: string;
}

/**
 * Matches `CreateClassInput` in class_service.rs exactly. `id`/
 * `created_at`/`updated_at`/`created_by`/`updated_by` are deliberately
 * absent — the backend generates or owns all of them (the latter two
 * always `null`, since no user/auth system exists yet).
 */
export interface CreateClassInput {
  teacher_id: number;
  name: string;
  level: string;
  capacity: number;
  description?: string;
  school_year: string;
}

/** Matches `UpdateClassInput` in class_service.rs exactly — identical shape to `CreateClassInput` (unlike `Employee`, `classes` has no field that's optional-on-create-but-required-on-update). */
export interface UpdateClassInput {
  teacher_id: number;
  name: string;
  level: string;
  capacity: number;
  description?: string;
  school_year: string;
}
