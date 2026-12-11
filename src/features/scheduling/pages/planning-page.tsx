import { useMemo, useState } from "react";
import { CalendarRange } from "lucide-react";

import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { PageHeader } from "@/components/page-header";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";

import { DeleteScheduleEntryDialog } from "../components/delete-schedule-entry-dialog";
import { ScheduleEntryFormDialog } from "../components/schedule-entry-form-dialog";
import { ALL, ScheduleFilters, type ClassFilterValue, type EmployeeFilterValue } from "../components/schedule-filters";
import { WeekNavigator } from "../components/week-navigator";
import { WeeklyScheduleGrid } from "../components/weekly-schedule-grid";
import { useScheduleEntries } from "../hooks/use-schedule-entries";
import { shiftWeek, todayIsoDate, weekRangeContaining } from "../lib/schedule-format";
import type { ListScheduleEntriesInput, ScheduleEntryRow } from "../types/schedule";

/**
 * Weekly Class Scheduling Foundation (Phase 13.1) — `/planning`. Loads
 * exactly one selected week at a time (never a full year, never
 * unbounded), with all class/employee filtering resolved
 * database-side by `list_schedule_entries_command`. Read actions only
 * mutate through `ScheduleEntryFormDialog`/`DeleteScheduleEntryDialog`
 * — this page itself never calls a mutation command directly.
 */
export function PlanningPage() {
  const [week, setWeek] = useState(() => weekRangeContaining(todayIsoDate()));
  const [classId, setClassId] = useState<ClassFilterValue>(ALL);
  const [employeeId, setEmployeeId] = useState<EmployeeFilterValue>(ALL);

  const [formOpen, setFormOpen] = useState(false);
  const [editingEntry, setEditingEntry] = useState<ScheduleEntryRow | null>(null);
  const [defaultDate, setDefaultDate] = useState<string | undefined>(undefined);
  const [deletingEntry, setDeletingEntry] = useState<ScheduleEntryRow | null>(null);

  const params = useMemo<ListScheduleEntriesInput>(
    () => ({ date_from: week.date_from, date_to: week.date_to, class_id: classId === ALL ? undefined : classId, employee_id: employeeId === ALL ? undefined : employeeId }),
    [week, classId, employeeId],
  );
  const { entries, loading, error, reload } = useScheduleEntries(params);

  function openCreateDialog(date: string) {
    setEditingEntry(null);
    setDefaultDate(date);
    setFormOpen(true);
  }

  function openEditDialog(entry: ScheduleEntryRow) {
    setEditingEntry(entry);
    setDefaultDate(undefined);
    setFormOpen(true);
  }

  const hasResults = (entries?.length ?? 0) > 0;
  const isInitialLoad = loading && entries === null;

  return (
    <div>
      <PageHeader title="Planning" subtitle="Organisez les activités hebdomadaires par classe, horaire et employé responsable." />

      <div className="mb-5 flex flex-col gap-4">
        <WeekNavigator
          week={week}
          onPrevious={() => setWeek((current) => shiftWeek(current, -1))}
          onCurrent={() => setWeek(weekRangeContaining(todayIsoDate()))}
          onNext={() => setWeek((current) => shiftWeek(current, 1))}
        />
        <ScheduleFilters classId={classId} onClassIdChange={setClassId} employeeId={employeeId} onEmployeeIdChange={setEmployeeId} />
      </div>

      <Card>
        <CardContent>
          {error ? (
            <ErrorState title="Impossible de charger le planning." description={error} onRetry={reload} />
          ) : isInitialLoad ? (
            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-7">
              {Array.from({ length: 7 }).map((_, index) => (
                <Skeleton key={index} className="h-40 w-full" />
              ))}
            </div>
          ) : !hasResults ? (
            <div className="flex flex-col gap-4">
              <EmptyState icon={CalendarRange} title="Aucune activité cette semaine" description="Utilisez le bouton « Ajouter » sous un jour pour planifier une activité." />
              <WeeklyScheduleGrid week={week} entries={[]} onAdd={openCreateDialog} onEdit={openEditDialog} onDelete={setDeletingEntry} />
            </div>
          ) : (
            <div className={loading ? "opacity-60 transition-opacity" : "transition-opacity"}>
              <WeeklyScheduleGrid week={week} entries={entries ?? []} onAdd={openCreateDialog} onEdit={openEditDialog} onDelete={setDeletingEntry} />
            </div>
          )}
        </CardContent>
      </Card>

      <ScheduleEntryFormDialog
        open={formOpen}
        onOpenChange={setFormOpen}
        entry={editingEntry}
        defaultDate={defaultDate}
        onSaved={reload}
      />

      {deletingEntry ? (
        <DeleteScheduleEntryDialog
          entry={deletingEntry}
          open={deletingEntry !== null}
          onOpenChange={(open) => { if (!open) setDeletingEntry(null); }}
          onDeleted={reload}
        />
      ) : null}
    </div>
  );
}
