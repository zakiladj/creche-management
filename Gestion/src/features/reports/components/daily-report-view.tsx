import { useMemo, useState } from "react";
import { CalendarCheck } from "lucide-react";

import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Card, CardContent } from "@/components/ui/card";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

import { STATUS_LABELS } from "@/features/attendance/lib/attendance-format";
import type { AttendanceStatus } from "@/features/attendance/types/attendance";

import { AttendanceReportPagination } from "./attendance-report-pagination";
import { AttendanceReportTable, AttendanceReportTableSkeleton } from "./attendance-report-table";
import { AttendanceSummaryCards } from "./attendance-summary-cards";
import { useAttendanceReportList } from "../hooks/use-attendance-report-list";
import { useAttendanceSummary } from "../hooks/use-attendance-summary";
import { useClassesForSelection } from "../hooks/use-classes-for-selection";
import { todayIsoDate } from "../lib/report-format";
import type { AttendanceReportFilterInput, AttendanceReportListInput } from "../types/report";

const ALL_CLASSES = "ALL" as const;
type ClassFilterValue = number | typeof ALL_CLASSES;

const ALL_STATUSES = "ALL" as const;
type StatusFilterValue = AttendanceStatus | typeof ALL_STATUSES;

const DEFAULT_PAGE_SIZE = 25;

/**
 * Daily Attendance Report ("Rapport journalier de présence") — a
 * single date's summary and detail list, filterable by class/status.
 * Read-only: nothing here can mark, edit, or scan an attendance
 * record (see Manual Attendance / Barcode Scanner for that).
 */
export function DailyReportView() {
  const [date, setDate] = useState(todayIsoDate());
  const [classId, setClassId] = useState<ClassFilterValue>(ALL_CLASSES);
  const [status, setStatus] = useState<StatusFilterValue>(ALL_STATUSES);
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);

  const { classes, loading: classesLoading } = useClassesForSelection();

  const summaryParams = useMemo<AttendanceReportFilterInput>(
    () => ({
      date_from: date,
      date_to: date,
      class_id: classId === ALL_CLASSES ? undefined : classId,
      status: status === ALL_STATUSES ? undefined : status,
    }),
    [date, classId, status],
  );
  const { summary, loading: summaryLoading, error: summaryError, reload: reloadSummary } = useAttendanceSummary(summaryParams);

  const listParams = useMemo<AttendanceReportListInput>(
    () => ({ ...summaryParams, page, page_size: pageSize, sort_by: "date", sort_direction: "ASC" }),
    [summaryParams, page, pageSize],
  );
  const { data, loading: listLoading, error: listError, reload: reloadList } = useAttendanceReportList(listParams);

  function resetPage() {
    setPage(1);
  }

  const hasResults = (data?.items.length ?? 0) > 0;
  const isInitialLoad = listLoading && data === null;

  return (
    <div className="flex flex-col gap-4">
      <Card>
        <CardContent className="flex flex-col gap-4">
          <div className="flex flex-col gap-4 sm:flex-row sm:items-end">
            <div className="flex flex-1 flex-col gap-1.5">
              <Label htmlFor="daily-report-date-day">Date</Label>
              <FrenchDateSelect
                idPrefix="daily-report-date"
                value={date}
                onChange={(value) => {
                  setDate(value);
                  resetPage();
                }}
                minYear={new Date().getFullYear() - 3}
                maxYear={new Date().getFullYear() + 1}
              />
            </div>

            <div className="flex flex-1 flex-col gap-1.5">
              <Label htmlFor="daily-report-class">Classe</Label>
              <Select
                value={String(classId)}
                onValueChange={(value) => {
                  setClassId(value === ALL_CLASSES ? ALL_CLASSES : Number(value));
                  resetPage();
                }}
              >
                <SelectTrigger id="daily-report-class" className="w-full" disabled={classesLoading}>
                  <SelectValue placeholder="Toutes les classes">
                    {(raw: string) => {
                      if (raw === ALL_CLASSES) return "Toutes les classes";
                      return classes.find((klass) => String(klass.id) === raw)?.name ?? "Toutes les classes";
                    }}
                  </SelectValue>
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={ALL_CLASSES}>Toutes les classes</SelectItem>
                  {classes.map((klass) => (
                    <SelectItem key={klass.id} value={String(klass.id)}>
                      {klass.name}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>

            <div className="flex flex-1 flex-col gap-1.5">
              <Label htmlFor="daily-report-status">Statut</Label>
              <Select
                value={status}
                onValueChange={(value) => {
                  setStatus(value as StatusFilterValue);
                  resetPage();
                }}
              >
                <SelectTrigger id="daily-report-status" className="w-full">
                  <SelectValue placeholder="Tous les statuts">
                    {(value: StatusFilterValue) => (value === ALL_STATUSES ? "Tous les statuts" : STATUS_LABELS[value])}
                  </SelectValue>
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={ALL_STATUSES}>Tous les statuts</SelectItem>
                  <SelectItem value="PRESENT">{STATUS_LABELS.PRESENT}</SelectItem>
                  <SelectItem value="ABSENT">{STATUS_LABELS.ABSENT}</SelectItem>
                  <SelectItem value="LATE">{STATUS_LABELS.LATE}</SelectItem>
                  <SelectItem value="EXCUSED">{STATUS_LABELS.EXCUSED}</SelectItem>
                </SelectContent>
              </Select>
            </div>
          </div>
        </CardContent>
      </Card>

      {summaryError ? (
        <ErrorState title="Impossible de charger le résumé." description={summaryError} onRetry={reloadSummary} />
      ) : !summaryLoading && summary ? (
        <AttendanceSummaryCards summary={summary} />
      ) : null}

      <Card>
        <CardContent className="flex flex-col gap-4">
          {listError ? (
            <ErrorState title="Impossible de charger le rapport journalier." description={listError} onRetry={reloadList} />
          ) : isInitialLoad ? (
            <AttendanceReportTableSkeleton rows={pageSize > 8 ? 8 : pageSize} />
          ) : !hasResults ? (
            <EmptyState icon={CalendarCheck} title="Aucune présence enregistrée" description="Aucune présence ne correspond à ces filtres pour cette date." />
          ) : (
            <div className={listLoading ? "opacity-60 transition-opacity" : "transition-opacity"}>
              <AttendanceReportTable data={data!.items} />
              <AttendanceReportPagination
                page={data!.page}
                pageSize={data!.page_size}
                totalItems={data!.total_items}
                totalPages={data!.total_pages}
                onPageChange={setPage}
                onPageSizeChange={(nextPageSize) => {
                  setPageSize(nextPageSize);
                  resetPage();
                }}
              />
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
