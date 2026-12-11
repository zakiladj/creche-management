import { useMemo, useState } from "react";
import { CalendarCheck, UserRound } from "lucide-react";

import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Card, CardContent } from "@/components/ui/card";
import { Label } from "@/components/ui/label";

import type { Child } from "@/features/children/types/child";

import { AttendanceReportPagination } from "./attendance-report-pagination";
import { AttendanceReportTable, AttendanceReportTableSkeleton } from "./attendance-report-table";
import { AttendanceSummaryCards } from "./attendance-summary-cards";
import { ChildSearchSelect } from "./child-search-select";
import { useAttendanceReportList } from "../hooks/use-attendance-report-list";
import { useChildAttendanceSummary } from "../hooks/use-child-attendance-summary";
import { NOT_RECORDED_FR } from "../lib/report-format";
import type { AttendanceReportListInput, ChildAttendanceSummaryInput } from "../types/report";

const DEFAULT_PAGE_SIZE = 25;
const CURRENT_YEAR = new Date().getFullYear();

/**
 * Child Attendance Report — one child's attendance summary and full
 * history over an (optionally open-ended) date range. Average
 * check-in/check-out times are offered here only — see
 * `attendance_report_repository::get_average_check_times`'s own doc
 * comment for why this was not built for Class/Period too.
 */
export function ChildReportView() {
  const [selectedChild, setSelectedChild] = useState<Child | null>(null);
  const [dateFrom, setDateFrom] = useState("");
  const [dateTo, setDateTo] = useState("");
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);

  const summaryParams = useMemo<ChildAttendanceSummaryInput | null>(
    () =>
      selectedChild === null
        ? null
        : { child_id: selectedChild.id, date_from: dateFrom || undefined, date_to: dateTo || undefined },
    [selectedChild, dateFrom, dateTo],
  );
  const { summary, loading: summaryLoading, error: summaryError, reload: reloadSummary } = useChildAttendanceSummary(summaryParams);

  const listParams = useMemo<AttendanceReportListInput>(
    () => ({
      child_id: selectedChild?.id,
      date_from: dateFrom || undefined,
      date_to: dateTo || undefined,
      page,
      page_size: pageSize,
      sort_by: "date",
      sort_direction: "DESC",
    }),
    [selectedChild, dateFrom, dateTo, page, pageSize],
  );
  const { data, loading: listLoading, error: listError, reload: reloadList } = useAttendanceReportList(listParams);

  function resetPage() {
    setPage(1);
  }

  function handleSelectChild(child: Child) {
    setSelectedChild(child);
    resetPage();
  }

  const hasChildSelected = selectedChild !== null;
  const hasResults = (data?.items.length ?? 0) > 0;
  const isInitialLoad = listLoading && data === null;

  return (
    <div className="flex flex-col gap-4">
      <Card>
        <CardContent className="flex flex-col gap-4">
          <div className="flex flex-col gap-1.5">
            <Label>Enfant</Label>
            <ChildSearchSelect onSelect={handleSelectChild} />
            {selectedChild ? (
              <p className="text-sm text-muted-foreground">
                Enfant sélectionné : <span className="font-medium text-foreground">{selectedChild.first_name} {selectedChild.last_name}</span> ({selectedChild.registration_number})
              </p>
            ) : null}
          </div>

          <div className="flex flex-col gap-4 sm:flex-row sm:items-end">
            <div className="flex flex-1 flex-col gap-1.5">
              <Label htmlFor="child-report-date-from-day">Du (optionnel)</Label>
              <FrenchDateSelect
                idPrefix="child-report-date-from"
                value={dateFrom}
                onChange={(value) => {
                  setDateFrom(value);
                  resetPage();
                }}
                minYear={CURRENT_YEAR - 5}
                maxYear={CURRENT_YEAR + 1}
              />
            </div>

            <div className="flex flex-1 flex-col gap-1.5">
              <Label htmlFor="child-report-date-to-day">Au (optionnel)</Label>
              <FrenchDateSelect
                idPrefix="child-report-date-to"
                value={dateTo}
                onChange={(value) => {
                  setDateTo(value);
                  resetPage();
                }}
                minYear={CURRENT_YEAR - 5}
                maxYear={CURRENT_YEAR + 1}
              />
            </div>
          </div>
        </CardContent>
      </Card>

      {!hasChildSelected ? (
        <EmptyState icon={UserRound} title="Sélectionnez un enfant" description="Recherchez un enfant pour afficher son rapport de présence." />
      ) : summaryError ? (
        <ErrorState title="Impossible de charger le résumé." description={summaryError} onRetry={reloadSummary} />
      ) : !summaryLoading && summary ? (
        <>
          <p className="text-sm text-muted-foreground">
            Classe actuelle : {summary.current_class_name ?? "Aucune classe affectée"}
          </p>
          <AttendanceSummaryCards summary={summary.summary} />
          <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <Card size="sm">
              <CardContent>
                <p className="text-xs text-muted-foreground">Heure d'entrée moyenne</p>
                <p className="text-lg font-semibold text-foreground">{summary.average_check_in_time ?? NOT_RECORDED_FR}</p>
              </CardContent>
            </Card>
            <Card size="sm">
              <CardContent>
                <p className="text-xs text-muted-foreground">Heure de sortie moyenne</p>
                <p className="text-lg font-semibold text-foreground">{summary.average_check_out_time ?? NOT_RECORDED_FR}</p>
              </CardContent>
            </Card>
          </div>
        </>
      ) : null}

      {hasChildSelected ? (
        <Card>
          <CardContent className="flex flex-col gap-4">
            {listError ? (
              <ErrorState title="Impossible de charger l'historique." description={listError} onRetry={reloadList} />
            ) : isInitialLoad ? (
              <AttendanceReportTableSkeleton rows={pageSize > 8 ? 8 : pageSize} />
            ) : !hasResults ? (
              <EmptyState icon={CalendarCheck} title="Aucune présence enregistrée" description="Cet enfant n'a aucune présence enregistrée sur cette période." />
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
