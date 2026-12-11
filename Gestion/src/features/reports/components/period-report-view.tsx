import { useMemo, useState } from "react";

import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { ErrorState } from "@/components/error-state";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Label } from "@/components/ui/label";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

import { DAY_TYPE_LABELS } from "@/features/subscriptions/lib/subscription-format";

import { AttendanceSummaryCards } from "./attendance-summary-cards";
import { usePeriodAttendanceOverview } from "../hooks/use-period-attendance-overview";
import { formatAttendanceRateFr, NOT_RECORDED_FR, startOfMonthIso, startOfWeekIso, todayIsoDate } from "../lib/report-format";
import type { PeriodAttendanceOverviewInput } from "../types/report";

type Preset = "today" | "week" | "month" | "custom";

const CURRENT_YEAR = new Date().getFullYear();

/**
 * Period / Monthly Attendance Overview — a broader summary over a
 * date range, with "Aujourd'hui"/"Cette semaine"/"Ce mois"/"Période
 * personnalisée" presets, plus the optional "by class" and "by
 * HALF_DAY/FULL_DAY" breakdowns. No chart library introduced — tables
 * and stat cards only, per this phase's own instruction.
 */
export function PeriodReportView() {
  const [preset, setPreset] = useState<Preset>("today");
  const [customDateFrom, setCustomDateFrom] = useState(todayIsoDate());
  const [customDateTo, setCustomDateTo] = useState(todayIsoDate());

  const { dateFrom, dateTo } = useMemo(() => {
    const today = todayIsoDate();
    switch (preset) {
      case "today":
        return { dateFrom: today, dateTo: today };
      case "week":
        return { dateFrom: startOfWeekIso(), dateTo: today };
      case "month":
        return { dateFrom: startOfMonthIso(), dateTo: today };
      case "custom":
        return { dateFrom: customDateFrom, dateTo: customDateTo };
    }
  }, [preset, customDateFrom, customDateTo]);

  const params = useMemo<PeriodAttendanceOverviewInput>(() => ({ date_from: dateFrom, date_to: dateTo }), [dateFrom, dateTo]);
  const { overview, loading, error, reload } = usePeriodAttendanceOverview(params);

  return (
    <div className="flex flex-col gap-4">
      <Card>
        <CardContent className="flex flex-col gap-4">
          <div className="flex flex-wrap items-center gap-2">
            <Button variant={preset === "today" ? "default" : "outline"} size="sm" onClick={() => setPreset("today")}>
              Aujourd'hui
            </Button>
            <Button variant={preset === "week" ? "default" : "outline"} size="sm" onClick={() => setPreset("week")}>
              Cette semaine
            </Button>
            <Button variant={preset === "month" ? "default" : "outline"} size="sm" onClick={() => setPreset("month")}>
              Ce mois
            </Button>
            <Button variant={preset === "custom" ? "default" : "outline"} size="sm" onClick={() => setPreset("custom")}>
              Entre deux dates
            </Button>
          </div>

          {preset === "custom" ? (
            <div className="flex flex-col gap-4 sm:flex-row sm:items-end">
              <div className="flex flex-1 flex-col gap-1.5">
                <Label htmlFor="period-report-date-from-day">Du</Label>
                <FrenchDateSelect
                  idPrefix="period-report-date-from"
                  value={customDateFrom}
                  onChange={setCustomDateFrom}
                  minYear={CURRENT_YEAR - 3}
                  maxYear={CURRENT_YEAR + 1}
                />
              </div>
              <div className="flex flex-1 flex-col gap-1.5">
                <Label htmlFor="period-report-date-to-day">Au</Label>
                <FrenchDateSelect
                  idPrefix="period-report-date-to"
                  value={customDateTo}
                  onChange={setCustomDateTo}
                  minYear={CURRENT_YEAR - 3}
                  maxYear={CURRENT_YEAR + 1}
                />
              </div>
            </div>
          ) : null}
        </CardContent>
      </Card>

      {error ? (
        <ErrorState title="Impossible de charger l'aperçu de la période." description={error} onRetry={reload} />
      ) : loading && !overview ? (
        <Skeleton className="h-24 w-full" />
      ) : overview ? (
        <>
          <AttendanceSummaryCards summary={overview.summary} />

          <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
            <Card>
              <CardHeader>
                <CardTitle>Par classe</CardTitle>
              </CardHeader>
              <CardContent>
                {overview.by_class.length === 0 ? (
                  <p className="text-sm text-muted-foreground">Aucune donnée pour cette période.</p>
                ) : (
                  <Table>
                    <TableHeader>
                      <TableRow>
                        <TableHead>Classe</TableHead>
                        <TableHead>Total</TableHead>
                        <TableHead>Taux de présence</TableHead>
                      </TableRow>
                    </TableHeader>
                    <TableBody>
                      {overview.by_class.map((row) => (
                        <TableRow key={row.class_id}>
                          <TableCell className="font-medium text-foreground">{row.class_name}</TableCell>
                          <TableCell>{row.summary.total}</TableCell>
                          <TableCell>{formatAttendanceRateFr(row.summary.attendance_rate)}</TableCell>
                        </TableRow>
                      ))}
                    </TableBody>
                  </Table>
                )}
              </CardContent>
            </Card>

            <Card>
              <CardHeader>
                <CardTitle>Par type de journée</CardTitle>
              </CardHeader>
              <CardContent>
                {overview.by_day_type.length === 0 ? (
                  <p className="text-sm text-muted-foreground">Aucune donnée pour cette période.</p>
                ) : (
                  <Table>
                    <TableHeader>
                      <TableRow>
                        <TableHead>Type de journée</TableHead>
                        <TableHead>Total</TableHead>
                        <TableHead>Taux de présence</TableHead>
                      </TableRow>
                    </TableHeader>
                    <TableBody>
                      {overview.by_day_type.map((row) => (
                        <TableRow key={row.day_type ?? "unresolved"}>
                          <TableCell className="font-medium text-foreground">
                            {row.day_type ? DAY_TYPE_LABELS[row.day_type] : NOT_RECORDED_FR}
                          </TableCell>
                          <TableCell>{row.summary.total}</TableCell>
                          <TableCell>{formatAttendanceRateFr(row.summary.attendance_rate)}</TableCell>
                        </TableRow>
                      ))}
                    </TableBody>
                  </Table>
                )}
              </CardContent>
            </Card>
          </div>
        </>
      ) : null}
    </div>
  );
}
