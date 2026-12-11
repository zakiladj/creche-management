import type { Module, ModulePermission, UserRole } from "@/features/auth/types/auth";

export interface User {
  id: number;
  full_name: string;
  username: string;
  role: UserRole;
  is_active: boolean;
  created_at: string;
  updated_at: string;
}

export interface UserWithPermissions {
  user: User;
  /** Always all 11 modules, omitted ones defaulted to `can_view: false, can_manage: false` (backend's own `with_every_module`) — empty for an `ADMIN`. */
  permissions: ModulePermission[];
}

export interface CreateUserInput {
  full_name: string;
  username: string;
  password: string;
  confirm_password: string;
  role: UserRole;
  /** `null`/omitted defaults to the backend's own canonical `DEFAULT_ASSISTANT_PERMISSIONS`; ignored entirely for `ADMIN`. */
  permissions?: ModulePermissionInput[] | null;
}

export interface UpdateUserProfileInput {
  full_name: string;
  username: string;
}

export interface ResetPasswordInput {
  new_password: string;
  confirm_password: string;
}

export interface ModulePermissionInput {
  module: Module;
  can_view: boolean;
  can_manage: boolean;
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface UserApiError {
  kind: "Validation" | "NotFound" | "Database" | "Unauthenticated" | "Forbidden";
  message: string;
}
