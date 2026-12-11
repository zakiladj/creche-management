import { CalendarCheck, CalendarX, Clock, FileCheck, Percent, Users } from "lucide-react";

import { StatCard } from "@/components/stat-card";

import { formatAttendanceRateFr } from "../lib/report-format";
import type { AttendanceSummary } from "../types/report";

/**
 * The one shared stat-card row reused by every report (Daily, Class,
 * Child, Period) — reuses the existing `StatCard` component (rule 26)
 * rather than a report-specific one-off, so every report presents the
 * exact same 6 numbers in the exact same visual shape.
 */
export function AttendanceSummaryCards({ summary }: { summary: AttendanceSummary }) {
  return (
    <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
      <StatCard icon={Users} label="Total" value={summary.total} />
      <StatCard icon={CalendarCheck} label="Présents" value={summary.present} />
      <StatCard icon={CalendarX} label="Absents" value={summary.absent} />
      <StatCard icon={Clock} label="Retards" value={summary.late} />
      <StatCard icon={FileCheck} label="Justifiés" value={summary.excused} />
      <StatCard icon={Percent} label="Taux de présence" value={formatAttendanceRateFr(summary.attendance_rate)} />
    </div>
  );
}
