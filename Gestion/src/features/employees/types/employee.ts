/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/employee.rs and
 * src-tauri/src/services/employee_service.rs). Field names are
 * snake_case on purpose: the Rust structs have no
 * `#[serde(rename_all = "camelCase")]`, so the JSON crossing the IPC
 * boundary keeps the Rust field names as-is — same convention as
 * `types/parent.ts`.
 */

/**
 * Business enum values stay English internally (rule 45) — exactly what
 * the Rust backend serializes/expects, matching `EmployeeType` in
 * `models/employee.rs`. `OTHER` is the deliberate catch-all this
 * business requirement named explicitly, so a future employee role that
 * doesn't fit the first five is never a hard blocker.
 */
export type EmployeeType = "TEACHER" | "RECEPTION" | "AIDE" | "CLEANING" | "DIRECTOR" | "OTHER";

/**
 * Lifecycle status (Phase 10.1.1) — matches `EmployeeStatus` in
 * `models/employee.rs`. An employee is never hard-deleted to represent
 * "no longer active": `INACTIVE` is the only supported way to do that,
 * and the row (and every attached file) stays in the database.
 */
export type EmployeeStatus = "ACTIVE" | "INACTIVE";

export interface Employee {
  id: number;
  first_name: string;
  last_name: string;
  phone: string;
  secondary_phone: string | null;
  email: string | null;
  address: string | null;
  employee_type: EmployeeType;
  status: EmployeeStatus;
  /** Absolute path — see `photo_path` on `Child`; resolved server-side only, never sent as-is to the UI (use `getEmployeePhotoPreview`). */
  photo_path: string | null;
  barcode_code: string | null;
  salary: number | null;
  level: string | null;
  /** Path *relative* to the app-local data directory — never rendered directly; only `identity_document_name` is safe to display. */
  identity_document_path: string | null;
  identity_document_name: string | null;
  diploma_path: string | null;
  diploma_name: string | null;
  /** ISO-8601 date (`YYYY-MM-DD`). */
  hire_date: string | null;
  /** RFC3339 UTC timestamp. */
  created_at: string;
  /** RFC3339 UTC timestamp. */
  updated_at: string;
}

/** Generic paginated result, matching `PagedResult<T>` in models/mod.rs — kept self-contained per feature, same as `types/parent.ts`/`types/child.ts`. */
export interface PagedResult<T> {
  items: T[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

/** Sort fields accepted by the backend whitelist (see `ALLOWED_SORT_COLUMNS` in `employee_repository.rs`). */
export type EmployeeSortField = "first_name" | "last_name" | "phone" | "employee_type" | "status" | "created_at";

export type SortDirection = "asc" | "desc";

/**
 * Matches `ListEmployeesInput` in employee_service.rs. `employee_type`/
 * `status` let a caller — most importantly a future Class module — filter
 * down to, e.g., only active Teachers in one call
 * (`employee_type: "TEACHER", status: "ACTIVE"`).
 */
export interface EmployeesListParams {
  page?: number;
  page_size?: number;
  search?: string;
  employee_type?: EmployeeType;
  status?: EmployeeStatus;
  sort_by?: EmployeeSortField;
  sort_direction?: SortDirection;
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface EmployeeApiError {
  kind: "Validation" | "NotFound" | "Database";
  message: string;
}

/**
 * Matches `CreateEmployeeInput` in employee_service.rs exactly.
 * `id`/`created_at`/`updated_at`, `photo_path`, and both documents are
 * deliberately absent — the backend generates/owns them, or (for
 * files) they are attached in a second step after creation, exactly
 * like `CreateChildInput` excludes `photo_path`/
 * `medical_certificate_path`. `status` is optional — the backend
 * defaults it to `"ACTIVE"` when omitted.
 */
export interface CreateEmployeeInput {
  first_name: string;
  last_name: string;
  phone: string;
  secondary_phone?: string;
  email?: string;
  address?: string;
  employee_type: EmployeeType;
  status?: EmployeeStatus;
  barcode_code?: string;
  salary?: number;
  level?: string;
  hire_date?: string;
}

/**
 * Matches `UpdateEmployeeInput` in employee_service.rs exactly — same
 * shape as `CreateEmployeeInput` except `status` is required (an
 * existing employee's status is never ambiguous, so there is nothing to
 * default).
 */
export interface UpdateEmployeeInput {
  first_name: string;
  last_name: string;
  phone: string;
  secondary_phone?: string;
  email?: string;
  address?: string;
  employee_type: EmployeeType;
  status: EmployeeStatus;
  barcode_code?: string;
  salary?: number;
  level?: string;
  hire_date?: string;
}
