import { invoke } from "@tauri-apps/api/core";

import type { AuthenticatedUser, CreateFirstAdminInput, LoginInput } from "../types/auth";

/**
 * Centralized Tauri bridge for Authentication (Phase 16.1). UI
 * components must never call `invoke()` directly — they go through
 * functions here instead, mirroring every other feature's own
 * `*-api.ts`.
 */
export function isInitialized(): Promise<boolean> {
  return invoke<boolean>("is_initialized_command");
}

export function createFirstAdmin(input: CreateFirstAdminInput): Promise<AuthenticatedUser> {
  return invoke<AuthenticatedUser>("create_first_admin_command", { input });
}

export function login(input: LoginInput): Promise<AuthenticatedUser> {
  return invoke<AuthenticatedUser>("login_command", { input });
}

export function logout(): Promise<void> {
  return invoke<void>("logout_command");
}

/** `null` when nobody is logged in — never an error (a fresh app launch always starts with no session). */
export function getCurrentSession(): Promise<AuthenticatedUser | null> {
  return invoke<AuthenticatedUser | null>("get_current_session_command");
}
