import { invoke } from "@tauri-apps/api/core";

import type {
  DashboardActivity,
  DashboardAlerts,
  DashboardAttendance,
  DashboardChildren,
  DashboardFinance,
  DashboardGroups,
  EnrollmentTrend,
  TrendMonths,
} from "../types/dashboard-overview";

/**
 * Centralized Tauri bridge for the executive Dashboard (rule 42). One
 * read-only command per widget group, each permission-checked in the
 * backend — there is no combined endpoint by design.
 */
export const getDashboardChildren = () => invoke<DashboardChildren>("get_dashboard_children_command");

export const getDashboardEnrollmentTrend = (months: TrendMonths) =>
  invoke<EnrollmentTrend>("get_dashboard_enrollment_trend_command", { months });

export const getDashboardAttendance = () => invoke<DashboardAttendance>("get_dashboard_attendance_command");

export const getDashboardGroups = () => invoke<DashboardGroups>("get_dashboard_groups_command");

export const getDashboardFinance = () => invoke<DashboardFinance>("get_dashboard_finance_command");

export const getDashboardAlerts = () => invoke<DashboardAlerts>("get_dashboard_alerts_command");

export const getDashboardActivity = () => invoke<DashboardActivity>("get_dashboard_activity_command");
