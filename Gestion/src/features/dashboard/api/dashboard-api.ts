import { invoke } from "@tauri-apps/api/core";

import type { DashboardStats } from "../types/dashboard";

/**
 * Centralized Tauri bridge for the Dashboard. UI components must never
 * call `invoke()` directly — see `children-api.ts` for the same rule
 * applied to the Children feature.
 */
export function getDashboardStats(): Promise<DashboardStats> {
  return invoke<DashboardStats>("get_dashboard_stats");
}
