/** Business enum values stay English internally (rule 45) — only displayed labels are French. */
export type UserRole = "ADMIN" | "ASSISTANT";

/**
 * Every customizable module — deliberately excludes `"USERS"`: user
 * management is Admin-only and is never a row in this matrix (mirrors
 * `src-tauri/src/models/permission.rs::Module`).
 */
export type Module =
  | "CHILDREN"
  | "PARENTS"
  | "EMPLOYEES"
  | "CLASSES"
  | "SUBSCRIPTIONS"
  | "ATTENDANCE"
  | "FINANCE"
  | "REPORTS"
  | "PLANNING"
  | "NOTIFICATIONS"
  | "SETTINGS";

export interface ModulePermission {
  module: Module;
  can_view: boolean;
  can_manage: boolean;
}

/** The session-facing view returned by `login`/`create_first_admin`/`get_current_session`. */
export interface AuthenticatedUser {
  id: number;
  full_name: string;
  username: string;
  role: UserRole;
  /** Empty for `ADMIN` — full access is unconditional, never represented as rows. */
  permissions: ModulePermission[];
}

export interface LoginInput {
  username: string;
  password: string;
}

export interface CreateFirstAdminInput {
  full_name: string;
  username: string;
  password: string;
  confirm_password: string;
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs, including the two Phase 16.1 kinds. */
export interface AuthApiError {
  kind: "Validation" | "NotFound" | "Database" | "Unauthenticated" | "Forbidden";
  message: string;
}
