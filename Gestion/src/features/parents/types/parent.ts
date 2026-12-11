/**
 * Types mirroring the Rust backend exactly (see src-tauri/src/models/parent.rs
 * and src-tauri/src/services/parent_service.rs). Field names are snake_case
 * on purpose: the Rust structs have no `#[serde(rename_all = "camelCase")]`,
 * so the JSON crossing the IPC boundary keeps the Rust field names as-is.
 */

export interface Parent {
  id: number;
  first_name: string;
  last_name: string;
  phone: string;
  secondary_phone: string | null;
  email: string | null;
  address: string | null;
  profession: string | null;
  /** RFC3339 UTC timestamp. */
  created_at: string;
  /** RFC3339 UTC timestamp. */
  updated_at: string;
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
 * (see ALLOWED_SORT_COLUMNS in parent_repository.rs). Sending anything else
 * is rejected by the service layer.
 */
export type ParentSortField = "first_name" | "last_name" | "phone" | "created_at";

export type SortDirection = "asc" | "desc";

/** Matches `ListParentsInput` in parent_service.rs. */
export interface ParentsListParams {
  page?: number;
  page_size?: number;
  search?: string;
  sort_by?: ParentSortField;
  sort_direction?: SortDirection;
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface ParentApiError {
  kind: "Validation" | "NotFound" | "Database";
  message: string;
}

/**
 * Matches `CreateParentInput` in parent_service.rs exactly.
 * `id`/`created_at`/`updated_at` are deliberately absent — the backend
 * generates or owns all of them.
 */
export interface CreateParentInput {
  first_name: string;
  last_name: string;
  phone: string;
  secondary_phone?: string;
  email?: string;
  address?: string;
  profession?: string;
}

/**
 * Matches `UpdateParentInput` in parent_service.rs exactly — identical
 * shape to `CreateParentInput`, since unlike `children` there is no
 * backend-generated immutable field (no `registration_number` equivalent)
 * to omit here.
 */
export interface UpdateParentInput {
  first_name: string;
  last_name: string;
  phone: string;
  secondary_phone?: string;
  email?: string;
  address?: string;
  profession?: string;
}
