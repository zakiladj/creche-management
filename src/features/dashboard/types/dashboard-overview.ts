import type { AuditLog } from "@/features/audit/types/audit";

/** Mirrors `models::dashboard_overview` (src-tauri) exactly. */

export interface RecentRegistration {
  child_id: number;
  first_name: string;
  last_name: string;
  enrollment_date: string;
  registration_number: string;
  group_name: string | null;
}

export interface UpcomingBirthday {
  child_id: number;
  first_name: string;
  last_name: string;
  next_birthday: string;
  turning_age: number;
  days_until: number;
}

export interface DashboardChildren {
  active_children: number;
  total_children: number;
  new_this_month: number;
  new_previous_month: number;
  unassigned_active_children: number;
  recent_registrations: RecentRegistration[];
  upcoming_birthdays: UpcomingBirthday[];
}

export interface EnrollmentTrendPoint {
  month: string;
  new_registrations: number;
  is_current_month: boolean;
}

export type TrendMonths = 3 | 6 | 12;

export interface EnrollmentTrend {
  months: number;
  points: EnrollmentTrendPoint[];
}

export interface AttendanceDay {
  date: string;
  is_today: boolean;
  is_future: boolean;
  present: number;
  absent: number;
  excused: number;
  recorded: number;
  typically_open: boolean;
}

export interface DashboardAttendance {
  date: string;
  expected_children: number;
  present: number;
  late: number;
  absent: number;
  excused: number;
  recorded: number;
  not_recorded: number;
  week: AttendanceDay[];
}

export interface GroupShare {
  group_id: number;
  name: string;
  children_count: number;
  capacity: number;
  available_places: number;
}

export interface DashboardGroups {
  groups: GroupShare[];
  active_children: number;
  unassigned_active_children: number;
  total_capacity: number;
  occupied_places: number;
  occupancy_percent: number | null;
  full_groups: number;
}

export interface DashboardCashSession {
  session_id: number;
  status: "OPEN" | "CLOSED";
  theoretical_balance: number;
}

export interface DashboardFinance {
  period_start: string;
  period_end: string;
  collected: number;
  expenses: number;
  net_result: number;
  open_cash_session: DashboardCashSession | null;
  pending_payments_count: number;
  pending_payments_amount: number;
}

export type DashboardAlertKind =
  | "SUBSCRIPTIONS_EXPIRED"
  | "SUBSCRIPTIONS_EXPIRING_SOON"
  | "PAYMENTS_PENDING"
  | "ATTENDANCE_NOT_RECORDED"
  | "GROUPS_FULL"
  | "BACKUP_MISSING"
  | "BACKUP_STALE"
  | "CASH_UNASSIGNED";

export type DashboardAlertSeverity = "CRITICAL" | "WARNING" | "INFO";

export interface DashboardAlert {
  kind: DashboardAlertKind;
  severity: DashboardAlertSeverity;
  count: number;
}

export interface DashboardAlerts {
  items: DashboardAlert[];
}

export interface DashboardActivity {
  items: AuditLog[];
}
