import type { AuditLog } from "@/features/audit/types/audit";
import { AUDIT_ACTION_LABELS, AUDIT_MODULE_LABELS } from "@/features/audit/lib/audit-format";
import type { Module } from "@/features/auth/types/auth";
import type {
  AttendanceDay,
  DashboardAlert,
  DashboardAlertKind,
  EnrollmentTrendPoint,
  UpcomingBirthday,
} from "../types/dashboard-overview";

const MONTH_SHORT_FR = ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."];
const MONTH_LONG_FR = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];
/** Monday-first, matching the backend week. */
const WEEKDAY_SHORT_FR = ["Lun", "Mar", "Mer", "Jeu", "Ven", "Sam", "Dim"];

/** `YYYY-MM` → "mars" (+ year when it is not the current one's). */
export function formatTrendMonth(month: string, withYear = false): string {
  const [year, m] = month.split("-");
  const label = MONTH_SHORT_FR[Number(m) - 1] ?? month;
  return withYear ? `${label} ${year.slice(2)}` : label;
}

export function formatLongDateFr(date: Date): string {
  const weekday = ["dimanche", "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi"][date.getDay()];
  return `${weekday} ${date.getDate()} ${MONTH_LONG_FR[date.getMonth()]} ${date.getFullYear()}`;
}

export function weekdayShortFr(isoDate: string): string {
  const [y, m, d] = isoDate.split("-").map(Number);
  const jsDay = new Date(y, m - 1, d).getDay(); // 0 = Sunday
  return WEEKDAY_SHORT_FR[(jsDay + 6) % 7];
}

/** "12 mars" from an ISO date, without any timezone shift. */
export function formatDayMonthFr(isoDate: string): string {
  const [, m, d] = isoDate.split("-").map(Number);
  return `${d} ${MONTH_LONG_FR[m - 1]}`;
}

/** Whole-number or one-decimal percentage, "—" when unavailable. */
export function formatPercent(value: number | null): string {
  if (value === null || !Number.isFinite(value)) return "—";
  return `${new Intl.NumberFormat("fr-FR", { maximumFractionDigits: 1 }).format(value)} %`;
}

export interface Delta {
  /** Signed difference to the comparison value. */
  diff: number;
  direction: "up" | "down" | "flat";
}

export function computeDelta(current: number, previous: number): Delta {
  const diff = current - previous;
  return { diff, direction: diff > 0 ? "up" : diff < 0 ? "down" : "flat" };
}

export function formatDelta(delta: Delta, previousLabel: string): string {
  if (delta.direction === "flat") return `Stable vs ${previousLabel}`;
  const sign = delta.diff > 0 ? "+" : "−";
  return `${sign}${Math.abs(delta.diff)} vs ${previousLabel}`;
}

// --- Charts ---

export interface NiceScale {
  max: number;
  ticks: number[];
}

/** A y-axis maximum/ticks that always includes the data and never collapses to 0. */
export function niceScale(maxValue: number, tickCount = 4): NiceScale {
  const safe = Math.max(maxValue, 1);
  const rough = safe / tickCount;
  const magnitude = Math.pow(10, Math.floor(Math.log10(rough)));
  const step = [1, 2, 5, 10].map((m) => m * magnitude).find((s) => s >= rough) ?? magnitude * 10;
  const max = Math.ceil(safe / step) * step;
  const ticks: number[] = [];
  for (let v = 0; v <= max + 1e-9; v += step) ticks.push(Math.round(v));
  return { max, ticks };
}

export function trendSummary(points: EnrollmentTrendPoint[]): { total: number; best: EnrollmentTrendPoint | null } {
  const total = points.reduce((sum, p) => sum + p.new_registrations, 0);
  const best = points.reduce<EnrollmentTrendPoint | null>((acc, p) => (p.new_registrations > 0 && (!acc || p.new_registrations > acc.new_registrations) ? p : acc), null);
  return { total, best };
}

export type DayState = "future" | "unrecorded" | "closed" | "recorded";

/**
 * Distinguishes a day nobody filled in (`unrecorded`) from a genuine zero,
 * and from a weekday the crèche evidently does not open (`closed`).
 */
export function attendanceDayState(day: AttendanceDay): DayState {
  if (day.is_future) return "future";
  if (day.recorded > 0) return "recorded";
  return day.typically_open ? "unrecorded" : "closed";
}

export const DAY_STATE_LABELS: Record<DayState, string> = {
  future: "À venir",
  unrecorded: "Non saisi",
  closed: "Fermé / sans données",
  recorded: "Saisi",
};

/** Segment colors cycle through the dashboard palette, never an unbounded hue range. */
export const GROUP_COLOR_VARS = ["--dash-violet", "--dash-blue", "--dash-teal", "--dash-cyan", "--dash-amber", "--dash-green"];

export function groupColor(index: number): string {
  return `var(${GROUP_COLOR_VARS[index % GROUP_COLOR_VARS.length]})`;
}

// --- Alerts ---

export interface AlertPresentation {
  title: string;
  hint: string;
  to: string;
  module: Module | null;
}

export function alertPresentation(alert: DashboardAlert): AlertPresentation {
  const n = alert.count;
  const plural = n > 1;
  const map: Record<DashboardAlertKind, AlertPresentation> = {
    SUBSCRIPTIONS_EXPIRED: {
      title: `${n} abonnement${plural ? "s" : ""} expiré${plural ? "s" : ""}`,
      hint: "À renouveler ou à clôturer",
      to: "/subscriptions",
      module: "SUBSCRIPTIONS",
    },
    SUBSCRIPTIONS_EXPIRING_SOON: {
      title: `${n} abonnement${plural ? "s" : ""} bientôt expiré${plural ? "s" : ""}`,
      hint: "Expiration dans moins de 5 jours",
      to: "/subscriptions",
      module: "SUBSCRIPTIONS",
    },
    PAYMENTS_PENDING: {
      title: `${n} paiement${plural ? "s" : ""} en attente`,
      hint: "Abonnements non soldés",
      to: "/finance/transactions",
      module: "FINANCE",
    },
    ATTENDANCE_NOT_RECORDED: {
      title: `${n} enfant${plural ? "s" : ""} sans présence saisie`,
      hint: "Aujourd'hui",
      to: "/attendance",
      module: "ATTENDANCE",
    },
    GROUPS_FULL: {
      title: `${n} groupe${plural ? "s" : ""} complet${plural ? "s" : ""}`,
      hint: "Capacité atteinte",
      to: "/groups",
      module: "CLASSES",
    },
    BACKUP_MISSING: { title: "Aucune sauvegarde effectuée", hint: "Créez une première sauvegarde", to: "/settings/creche", module: "SETTINGS" },
    BACKUP_STALE: {
      title: `Dernière sauvegarde il y a ${n} jour${plural ? "s" : ""}`,
      hint: "Une sauvegarde est recommandée chaque semaine",
      to: "/settings/creche",
      module: "SETTINGS",
    },
    CASH_UNASSIGNED: {
      title: `${n} encaissement${plural ? "s" : ""} non affecté${plural ? "s" : ""} à une caisse`,
      hint: "Espèces reçues sans caisse ouverte",
      to: "/finance/cash",
      module: "FINANCE",
    },
  };
  return map[alert.kind];
}

// --- Birthdays ---

export function formatBirthdayWhen(birthday: UpcomingBirthday): string {
  if (birthday.days_until === 0) return "Aujourd'hui";
  if (birthday.days_until === 1) return "Demain";
  return `Dans ${birthday.days_until} jours`;
}

export function formatTurningAge(age: number): string {
  return age === 1 ? "1 an" : `${age} ans`;
}

// --- Activity ---

/** One short French line for an audit entry, using the stored snapshot (rule 159). */
export function describeActivity(log: AuditLog): string {
  const action = AUDIT_ACTION_LABELS[log.action] ?? log.action;
  const module = AUDIT_MODULE_LABELS[log.module] ?? log.module;
  return log.entity_label ? `${action} — ${log.entity_label}` : `${action} (${module})`;
}

/** Initials for the activity avatar, "?" when the snapshot is blank. */
export function initialsOf(fullName: string): string {
  const letters = fullName
    .trim()
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part[0].toUpperCase());
  return letters.join("") || "?";
}

/** "il y a 5 min" from an RFC3339 UTC timestamp. */
export function formatRelativeFr(timestamp: string, now: Date = new Date()): string {
  const then = new Date(timestamp);
  if (Number.isNaN(then.getTime())) return "";
  const minutes = Math.max(0, Math.floor((now.getTime() - then.getTime()) / 60000));
  if (minutes < 1) return "à l'instant";
  if (minutes < 60) return `il y a ${minutes} min`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `il y a ${hours} h`;
  const days = Math.floor(hours / 24);
  return days === 1 ? "hier" : `il y a ${days} j`;
}
