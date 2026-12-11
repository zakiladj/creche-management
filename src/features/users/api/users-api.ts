import { invoke } from "@tauri-apps/api/core";

import type { ModulePermission } from "@/features/auth/types/auth";
import type { CreateUserInput, ModulePermissionInput, ResetPasswordInput, UpdateUserProfileInput, UserWithPermissions } from "../types/user";

/**
 * Centralized Tauri bridge for User Management (Phase 16.1) — Admin
 * -only on the backend (every one of these commands calls
 * `auth::require_admin` before anything else); UI components never
 * call `invoke()` directly.
 */
export function listUsers(): Promise<UserWithPermissions[]> {
  return invoke<UserWithPermissions[]>("list_users_command");
}

export function getUser(userId: number): Promise<UserWithPermissions> {
  return invoke<UserWithPermissions>("get_user_command", { userId });
}

/** The single canonical default Assistant profile — never duplicated as a separate frontend list. */
export function getDefaultAssistantPermissions(): Promise<ModulePermission[]> {
  return invoke<ModulePermission[]>("get_default_assistant_permissions_command");
}

export function createUser(input: CreateUserInput): Promise<UserWithPermissions> {
  return invoke<UserWithPermissions>("create_user_command", { input });
}

export function updateUserProfile(userId: number, input: UpdateUserProfileInput): Promise<UserWithPermissions> {
  return invoke<UserWithPermissions>("update_user_profile_command", { userId, input });
}

export function setUserActive(userId: number, isActive: boolean): Promise<UserWithPermissions> {
  return invoke<UserWithPermissions>("set_user_active_command", { userId, isActive });
}

export function resetUserPassword(userId: number, input: ResetPasswordInput): Promise<void> {
  return invoke<void>("reset_user_password_command", { userId, input });
}

export function updateUserPermissions(userId: number, permissions: ModulePermissionInput[]): Promise<UserWithPermissions> {
  return invoke<UserWithPermissions>("update_user_permissions_command", { userId, permissions });
}
