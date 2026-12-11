import { useMemo, useState } from "react";
import { CalendarCheck } from "lucide-react";

import { PageHeader } from "@/components/page-header";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Card, CardContent } from "@/components/ui/card";

import {
  ALL_CLASSES,
  ALL_STATUSES,
  AttendanceFilters,
  type ClassFilterValue,
  type StatusFilterValue,
} from "../components/attendance-filters";
import { AttendancePagination } from "../components/attendance-pagination";
import { AttendanceTable, AttendanceTableSkeleton } from "../components/attendance-table";
import { useAttendanceList } from "../hooks/use-attendance-list";
import { useClassesForSelection } from "../hooks/use-classes-for-selection";
import type { AttendanceListParams } from "../types/attendance";

const DEFAULT_PAGE_SIZE = 25;

/** Attendance History page (Phase 11) at `/attendance/history` — the crèche's full attendance ledger, filterable by class/status/date range. Mirrors `FinancialTransactionsPage`'s exact shape. */
export function AttendanceHistoryPage() {
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);
  const [classId, setClassId] = useState<ClassFilterValue>(ALL_CLASSES);
  const [status, setStatus] = useState<StatusFilterValue>(ALL_STATUSES);
  const [dateFrom, setDateFrom] = useState("");
  const [dateTo, setDateTo] = useState("");

  const { classes, loading: classesLoading } = useClassesForSelection();

  const queryParams = useMemo<AttendanceListParams>(
    () => ({
      page,
      page_size: pageSize,
      class_id: classId === ALL_CLASSES ? undefined : classId,
      status: status === ALL_STATUSES ? undefined : status,
      date_from: dateFrom || undefined,
      date_to: dateTo || undefined,
    }),
    [page, pageSize, classId, status, dateFrom, dateTo],
  );

  const { data, loading, error, reload } = useAttendanceList(queryParams);

  const isFiltered = classId !== ALL_CLASSES || status !== ALL_STATUSES || dateFrom !== "" || dateTo !== "";
  const hasResults = (data?.items.length ?? 0) > 0;
  const isInitialLoad = loading && data === null;

  function resetPage() {
    setPage(1);
  }

  function handleReset() {
    setClassId(ALL_CLASSES);
    setStatus(ALL_STATUSES);
    setDateFrom("");
    setDateTo("");
    setPage(1);
  }

  function handlePageSizeChange(nextPageSize: number) {
    setPageSize(nextPageSize);
    setPage(1);
  }

  return (
    <div>
      <PageHeader title="Historique des présences" subtitle="Consultez et filtrez l'ensemble des présences enregistrées." />

      <Card>
        <CardContent className="flex flex-col gap-4">
          <AttendanceFilters
            classId={classId}
            onClassIdChange={(value) => {
              setClassId(value);
              resetPage();
            }}
            classes={classes}
            classesLoading={classesLoading}
            status={status}
            onStatusChange={(value) => {
              setStatus(value);
              resetPage();
            }}
            dateFrom={dateFrom}
            onDateFromChange={(value) => {
              setDateFrom(value);
              resetPage();
            }}
            dateTo={dateTo}
            onDateToChange={(value) => {
              setDateTo(value);
              resetPage();
            }}
            onReset={handleReset}
          />

          {error ? (
            <ErrorState title="Impossible de charger l'historique des présences." description={error} onRetry={reload} />
          ) : isInitialLoad ? (
            <AttendanceTableSkeleton rows={pageSize > 8 ? 8 : pageSize} />
          ) : !hasResults ? (
            isFiltered ? (
              <EmptyState icon={CalendarCheck} title="Aucun résultat" description="Modifiez vos filtres." />
            ) : (
              <EmptyState
                icon={CalendarCheck}
                title="Aucune présence enregistrée"
                description="Les présences enregistrées manuellement ou par scan apparaîtront ici."
              />
            )
          ) : (
            <div className={loading ? "opacity-60 transition-opacity" : "transition-opacity"}>
              <AttendanceTable data={data!.items} />
              <AttendancePagination
                page={data!.page}
                pageSize={data!.page_size}
                totalItems={data!.total_items}
                totalPages={data!.total_pages}
                onPageChange={setPage}
                onPageSizeChange={handlePageSizeChange}
              />
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
