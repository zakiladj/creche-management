import { describe, expect, it } from "vitest";

import type { AttendanceDay, DashboardAlertKind } from "../types/dashboard-overview";
import {
  alertPresentation,
  attendanceDayState,
  computeDelta,
  formatBirthdayWhen,
  formatDelta,
  formatPercent,
  formatRelativeFr,
  formatTrendMonth,
  initialsOf,
  niceScale,
  weekdayShortFr,
} from "./dashboard-format";

function day(overrides: Partial<AttendanceDay>): AttendanceDay {
  return { date: "2026-03-10", is_today: false, is_future: false, present: 0, absent: 0, excused: 0, recorded: 0, typically_open: true, ...overrides };
}

describe("attendanceDayState", () => {
  it("tells apart future, recorded, unrecorded and closed days", () => {
    expect(attendanceDayState(day({ is_future: true }))).toBe("future");
    expect(attendanceDayState(day({ recorded: 3, present: 3 }))).toBe("recorded");
    expect(attendanceDayState(day({ typically_open: true }))).toBe("unrecorded");
    expect(attendanceDayState(day({ typically_open: false }))).toBe("closed");
  });

  it("treats a recorded day with only absences as recorded, not empty", () => {
    expect(attendanceDayState(day({ recorded: 2, absent: 2 }))).toBe("recorded");
  });
});

describe("niceScale", () => {
  it("never collapses to zero and always covers the data", () => {
    expect(niceScale(0).max).toBeGreaterThanOrEqual(1);
    for (const value of [1, 3, 7, 12, 47, 130, 999]) {
      const scale = niceScale(value);
      expect(scale.max).toBeGreaterThanOrEqual(value);
      expect(scale.ticks[0]).toBe(0);
      expect(scale.ticks[scale.ticks.length - 1]).toBe(scale.max);
    }
  });
});

describe("formatting", () => {
  it("formats months, weekdays and percentages in French", () => {
    expect(formatTrendMonth("2026-03")).toBe("mars");
    expect(formatTrendMonth("2025-12", true)).toBe("déc. 25");
    expect(weekdayShortFr("2026-03-09")).toBe("Lun");
    expect(weekdayShortFr("2026-03-15")).toBe("Dim");
    expect(formatPercent(null)).toBe("—");
    expect(formatPercent(62.5)).toContain("62,5");
  });

  it("describes deltas without inventing movement", () => {
    expect(formatDelta(computeDelta(5, 5), "mois dernier")).toBe("Stable vs mois dernier");
    expect(formatDelta(computeDelta(7, 5), "mois dernier")).toBe("+2 vs mois dernier");
    expect(formatDelta(computeDelta(3, 5), "mois dernier")).toBe("−2 vs mois dernier");
  });

  it("words birthdays and initials safely", () => {
    const b = (days_until: number) => ({ child_id: 1, first_name: "A", last_name: "B", next_birthday: "2026-03-11", turning_age: 3, days_until });
    expect(formatBirthdayWhen(b(0))).toBe("Aujourd'hui");
    expect(formatBirthdayWhen(b(1))).toBe("Demain");
    expect(formatBirthdayWhen(b(9))).toBe("Dans 9 jours");
    expect(initialsOf("  ")).toBe("?");
    expect(initialsOf("amina ben ali")).toBe("AB");
  });

  it("words relative time", () => {
    const now = new Date("2026-03-11T12:00:00Z");
    expect(formatRelativeFr("2026-03-11T11:58:00Z", now)).toBe("il y a 2 min");
    expect(formatRelativeFr("2026-03-11T09:00:00Z", now)).toBe("il y a 3 h");
    expect(formatRelativeFr("2026-03-10T11:00:00Z", now)).toBe("hier");
    expect(formatRelativeFr("garbage", now)).toBe("");
  });
});

describe("alertPresentation", () => {
  const kinds: DashboardAlertKind[] = [
    "SUBSCRIPTIONS_EXPIRED",
    "SUBSCRIPTIONS_EXPIRING_SOON",
    "PAYMENTS_PENDING",
    "ATTENDANCE_NOT_RECORDED",
    "GROUPS_FULL",
    "BACKUP_MISSING",
    "BACKUP_STALE",
    "CASH_UNASSIGNED",
  ];
  const existingRoutes = ["/subscriptions", "/finance/transactions", "/attendance", "/groups", "/settings/creche", "/finance/cash"];

  it("links every alert to a route that exists, with the real count in the title", () => {
    for (const kind of kinds) {
      const view = alertPresentation({ kind, severity: "WARNING", count: 4 });
      expect(existingRoutes).toContain(view.to);
      expect(view.title.length).toBeGreaterThan(0);
    }
    expect(alertPresentation({ kind: "PAYMENTS_PENDING", severity: "WARNING", count: 4 }).title).toContain("4");
    expect(alertPresentation({ kind: "PAYMENTS_PENDING", severity: "WARNING", count: 1 }).title).toBe("1 paiement en attente");
  });
});
