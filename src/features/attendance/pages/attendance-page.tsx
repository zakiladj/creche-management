import { useMemo, useState } from "react";
import { Link } from "react-router";
import { CalendarCheck, History, ScanLine, UsersRound } from "lucide-react";

import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { PageHeader } from "@/components/page-header";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

import { usePermission } from "@/features/auth/hooks/use-permission";

import { AttendanceRosterTable, AttendanceRosterTableSkeleton } from "../components/attendance-roster-table";
import { BarcodeScannerMode } from "../components/barcode-scanner-mode";
import { useAttendanceList } from "../hooks/use-attendance-list";
import { useClassRoster } from "../hooks/use-class-roster";
import { useClassesForSelection } from "../hooks/use-classes-for-selection";
import { todayIsoDate } from "../lib/attendance-format";
import type { AttendanceListParams, ChildAttendanceRow } from "../types/attendance";

const CURRENT_YEAR = new Date().getFullYear();

type Mode = "manual" | "scanner";

/**
 * Attendance page (Phase 11) at `/attendance` — daily manual
 * attendance per class, plus a Scanner mode reusing each child's
 * existing `registration_number` as a barcode identifier. Both modes
 * share this one route (no extra route needed beyond the placeholder
 * `navigation.ts` already had — see the approved plan's own "existing
 * files touched" section).
 */
export function AttendancePage() {
  const { manage: canManageAttendance } = usePermission("ATTENDANCE");
  const [mode, setMode] = useState<Mode>("manual");
  const [classId, setClassId] = useState<number | null>(null);
  const [date, setDate] = useState(todayIsoDate());

  const { classes, loading: classesLoading } = useClassesForSelection();
  const { roster, loading: rosterLoading, error: rosterError } = useClassRoster(classId);

  const attendanceParams = useMemo<AttendanceListParams>(
    () => ({
      class_id: classId ?? undefined,
      date_from: date,
      date_to: date,
      page: 1,
      page_size: 100,
    }),
    [classId, date],
  );
  const { data: attendanceData, loading: attendanceLoading, error: attendanceError, reload: reloadAttendance } =
    useAttendanceList(attendanceParams);

  const attendanceByChildId = useMemo(() => {
    const map = new Map<number, ChildAttendanceRow>();
    for (const row of attendanceData?.items ?? []) {
      map.set(row.child_id, row);
    }
    return map;
  }, [attendanceData]);

  const loading = rosterLoading || attendanceLoading;
  const error = rosterError ?? attendanceError;
  const hasClassAndDate = classId !== null && date !== "";

  return (
    <div>
      <div className="mb-5 flex flex-wrap items-start justify-between gap-3">
        <PageHeader title="Présences" subtitle="Enregistrez la présence quotidienne des enfants, manuellement ou par scan." />

        <Button variant="outline" render={<Link to="/attendance/history" />}>
          <History className="size-4" />
          Historique des présences
        </Button>
      </div>

      <div className="mb-5 flex items-center gap-2">
        <Button variant={mode === "manual" ? "default" : "outline"} onClick={() => setMode("manual")}>
          <UsersRound className="size-3.5" />
          Présence manuelle
        </Button>
        {canManageAttendance && (
          <Button variant={mode === "scanner" ? "default" : "outline"} onClick={() => setMode("scanner")}>
            <ScanLine className="size-3.5" />
            Scanner code-barres
          </Button>
        )}
      </div>

      {mode === "scanner" && canManageAttendance ? (
        <Card>
          <CardContent>
            <BarcodeScannerMode />
          </CardContent>
        </Card>
      ) : (
        <Card>
          <CardContent className="flex flex-col gap-4">
            <div className="flex flex-col gap-4 sm:flex-row sm:items-end">
              <div className="flex flex-1 flex-col gap-1.5">
                <Label htmlFor="attendance-class-select">Classe</Label>
                <Select
                  value={classId !== null ? String(classId) : ""}
                  onValueChange={(value) => setClassId(value ? Number(value) : null)}
                >
                  <SelectTrigger id="attendance-class-select" className="w-full" disabled={classesLoading}>
                    <SelectValue placeholder="Sélectionnez une classe">
                      {(raw: string) => classes.find((klass) => String(klass.id) === raw)?.name ?? "Sélectionnez une classe"}
                    </SelectValue>
                  </SelectTrigger>
                  <SelectContent>
                    {classes.map((klass) => (
                      <SelectItem key={klass.id} value={String(klass.id)}>
                        {klass.name}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>

              <div className="flex flex-1 flex-col gap-1.5">
                <Label htmlFor="attendance-date-day">Date</Label>
                <FrenchDateSelect
                  idPrefix="attendance-date"
                  value={date}
                  onChange={setDate}
                  minYear={CURRENT_YEAR - 1}
                  maxYear={CURRENT_YEAR + 1}
                />
              </div>
            </div>

            {!hasClassAndDate ? (
              <EmptyState icon={CalendarCheck} title="Sélectionnez une classe" description="Choisissez une classe et une date pour afficher la liste des enfants." />
            ) : error ? (
              <ErrorState title="Impossible de charger les présences." description={error} onRetry={reloadAttendance} />
            ) : loading ? (
              <AttendanceRosterTableSkeleton rows={roster.length || 6} />
            ) : roster.length === 0 ? (
              <EmptyState icon={UsersRound} title="Aucun enfant dans cette classe" description="Cette classe n'a aucun enfant actif affecté." />
            ) : (
              <AttendanceRosterTable
                roster={roster}
                attendanceByChildId={attendanceByChildId}
                classId={classId}
                date={date}
                onSaved={reloadAttendance}
              />
            )}
          </CardContent>
        </Card>
      )}
    </div>
  );
}
