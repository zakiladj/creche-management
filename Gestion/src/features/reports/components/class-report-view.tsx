import { useMemo, useState } from "react";
import { CalendarCheck, School } from "lucide-react";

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

import { AttendanceReportPagination } from "./attendance-report-pagination";
import { AttendanceReportTable, AttendanceReportTableSkeleton } from "./attendance-report-table";
import { AttendanceSummaryCards } from "./attendance-summary-cards";
import { useAttendanceReportList } from "../hooks/use-attendance-report-list";
import { useClassAttendanceSummary } from "../hooks/use-class-attendance-summary";
import { useClassesForSelection } from "../hooks/use-classes-for-selection";
import { todayIsoDate } from "../lib/report-format";
import type { AttendanceReportListInput, ClassAttendanceSummaryInput } from "../types/report";

const DEFAULT_PAGE_SIZE = 25;
const CURRENT_YEAR = new Date().getFullYear();

/**
 * Class Attendance Report — one class's attendance summary and detail
 * list over a date range. Uses each attendance row's own
 * *historically*-stored `class_id` (via the shared report query), so a
 * child who has since moved to a different class never has their past
 * attendance silently reattributed away from this class.
 */
export function ClassReportView() {
  const [classId, setClassId] = useState<number | null>(null);
  const [dateFrom, setDateFrom] = useState(todayIsoDate());
  const [dateTo, setDateTo] = useState(todayIsoDate());
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);

  const { classes, loading: classesLoading } = useClassesForSelection();

  const summaryParams = useMemo<ClassAttendanceSummaryInput | null>(
    () => (classId === null ? null : { class_id: classId, date_from: dateFrom, date_to: dateTo }),
    [classId, dateFrom, dateTo],
  );
  const { summary, loading: summaryLoading, error: summaryError, reload: reloadSummary } = useClassAttendanceSummary(summaryParams);

  const listParams = useMemo<AttendanceReportListInput>(
    () => ({ class_id: classId ?? undefined, date_from: dateFrom, date_to: dateTo, page, page_size: pageSize, sort_by: "date", sort_direction: "ASC" }),
    [classId, dateFrom, dateTo, page, pageSize],
  );
  const { data, loading: listLoading, error: listError, reload: reloadList } = useAttendanceReportList(listParams);

  function resetPage() {
    setPage(1);
  }

  const hasClassSelected = classId !== null;
  const hasResults = (data?.items.length ?? 0) > 0;
  const isInitialLoad = listLoading && data === null;

  return (
    <div className="flex flex-col gap-4">
      <Card>
        <CardContent className="flex flex-col gap-4">
          <div className="flex flex-col gap-4 sm:flex-row sm:items-end">
            <div className="flex flex-1 flex-col gap-1.5">
              <Label htmlFor="class-report-class">Classe</Label>
              <Select
                value={classId !== null ? String(classId) : ""}
                onValueChange={(value) => {
                  setClassId(value ? Number(value) : null);
                  resetPage();
                }}
              >
                <SelectTrigger id="class-report-class" className="w-full" disabled={classesLoading}>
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
              <Label htmlFor="class-report-date-from-day">Du</Label>
              <FrenchDateSelect
                idPrefix="class-report-date-from"
                value={dateFrom}
                onChange={(value) => {
                  setDateFrom(value);
                  resetPage();
                }}
                minYear={CURRENT_YEAR - 3}
                maxYear={CURRENT_YEAR + 1}
              />
            </div>

            <div className="flex flex-1 flex-col gap-1.5">
              <Label htmlFor="class-report-date-to-day">Au</Label>
              <FrenchDateSelect
                idPrefix="class-report-date-to"
                value={dateTo}
                onChange={(value) => {
                  setDateTo(value);
                  resetPage();
                }}
                minYear={CURRENT_YEAR - 3}
                maxYear={CURRENT_YEAR + 1}
              />
            </div>
          </div>
        </CardContent>
      </Card>

      {!hasClassSelected ? (
        <EmptyState icon={School} title="Sélectionnez une classe" description="Choisissez une classe pour afficher son rapport de présence." />
      ) : summaryError ? (
        <ErrorState title="Impossible de charger le résumé." description={summaryError} onRetry={reloadSummary} />
      ) : !summaryLoading && summary ? (
        <>
          <p className="text-sm text-muted-foreground">
            {summary.class_name} — {summary.total_children_in_class} enfant(s) actuellement inscrit(s) dans cette classe.
          </p>
          <AttendanceSummaryCards summary={summary.summary} />
        </>
      ) : null}

      {hasClassSelected ? (
        <Card>
          <CardContent className="flex flex-col gap-4">
            {listError ? (
              <ErrorState title="Impossible de charger le rapport de classe." description={listError} onRetry={reloadList} />
            ) : isInitialLoad ? (
              <AttendanceReportTableSkeleton rows={pageSize > 8 ? 8 : pageSize} />
            ) : !hasResults ? (
              <EmptyState icon={CalendarCheck} title="Aucune présence enregistrée" description="Aucune présence ne correspond à cette classe sur cette période." />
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
      ) : null}
    </div>
  );
}
