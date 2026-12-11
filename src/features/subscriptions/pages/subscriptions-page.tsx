import { useMemo, useState } from "react";
import { Link } from "react-router";
import { Repeat, Settings2 } from "lucide-react";

import { useClassesForSelection } from "@/features/children/hooks/use-classes-for-selection";
import { PageHeader } from "@/components/page-header";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";

import { SubscriptionFilters, ALL_CLASSES, ALL_STATUSES, type ClassFilterValue, type StatusFilterValue } from "../components/subscription-filters";
import { SubscriptionRowDetailDialog } from "../components/subscription-row-detail-dialog";
import { SubscriptionStatistics } from "../components/subscription-statistics";
import { SubscriptionPlansPagination } from "../components/subscription-plans-pagination";
import { SubscriptionsTable, SubscriptionsTableSkeleton } from "../components/subscriptions-table";
import { useChildSubscriptionsOverview } from "../hooks/use-child-subscriptions-overview";
import { useChildSubscriptionsOverviewStatistics } from "../hooks/use-child-subscriptions-overview-statistics";
import { useDebouncedValue } from "../hooks/use-debounced-value";
import { useSubscriptionPlansLookup } from "../hooks/use-subscription-plans-lookup";
import type { ChildSubscriptionOverviewRow, ChildSubscriptionsOverviewListParams } from "../types/subscription";

const DEFAULT_PAGE_SIZE = 25;
const SEARCH_DEBOUNCE_MS = 300;

/**
 * Subscription Monitoring page (Phase 10.6) at `/subscriptions` — a
 * centralized, cross-child view of every child's *current* subscription,
 * replacing the Subscription Plans list as this route's own page (the
 * plan template CRUD this route used to serve moved to
 * `/subscriptions/plans`; see `App.tsx`). Search/class/status/date-range
 * filters combine with pagination entirely server-side (rule 44); "Voir
 * détail"/"Imprimer reçu"/"Renouveler" all reuse existing, unmodified
 * components/commands — see `SubscriptionsTable`'s own doc comments for
 * each.
 */
export function SubscriptionsPage() {
  const [searchInput, setSearchInput] = useState("");
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);
  const [classId, setClassId] = useState<ClassFilterValue>(ALL_CLASSES);
  const [status, setStatus] = useState<StatusFilterValue>(ALL_STATUSES);
  const [startDateFrom, setStartDateFrom] = useState("");
  const [startDateTo, setStartDateTo] = useState("");
  const [endDateFrom, setEndDateFrom] = useState("");
  const [endDateTo, setEndDateTo] = useState("");
  const [detailRow, setDetailRow] = useState<ChildSubscriptionOverviewRow | null>(null);

  const debouncedSearch = useDebouncedValue(searchInput, SEARCH_DEBOUNCE_MS);

  const { classes, loading: classesLoading } = useClassesForSelection();
  const { plansById } = useSubscriptionPlansLookup();

  const queryParams = useMemo<ChildSubscriptionsOverviewListParams>(
    () => ({
      page,
      page_size: pageSize,
      search: debouncedSearch || undefined,
      class_id: classId === ALL_CLASSES ? undefined : classId,
      status: status === ALL_STATUSES ? undefined : status,
      start_date_from: startDateFrom || undefined,
      start_date_to: startDateTo || undefined,
      end_date_from: endDateFrom || undefined,
      end_date_to: endDateTo || undefined,
    }),
    [page, pageSize, debouncedSearch, classId, status, startDateFrom, startDateTo, endDateFrom, endDateTo],
  );

  const { data, loading, error, reload } = useChildSubscriptionsOverview(queryParams);
  const { statistics, loading: statisticsLoading, reload: reloadStatistics } = useChildSubscriptionsOverviewStatistics();

  const isFiltered =
    debouncedSearch.trim() !== "" ||
    classId !== ALL_CLASSES ||
    status !== ALL_STATUSES ||
    startDateFrom !== "" ||
    startDateTo !== "" ||
    endDateFrom !== "" ||
    endDateTo !== "";
  const hasResults = (data?.items.length ?? 0) > 0;
  const isInitialLoad = loading && data === null;

  function resetPage() {
    setPage(1);
  }

  function handleReset() {
    setSearchInput("");
    setClassId(ALL_CLASSES);
    setStatus(ALL_STATUSES);
    setStartDateFrom("");
    setStartDateTo("");
    setEndDateFrom("");
    setEndDateTo("");
    setPage(1);
  }

  function handlePageSizeChange(nextPageSize: number) {
    setPageSize(nextPageSize);
    setPage(1);
  }

  function handleRenewed() {
    reload();
    reloadStatistics();
  }

  return (
    <div>
      <div className="mb-5 flex flex-wrap items-start justify-between gap-3">
        <PageHeader
          title="Abonnements"
          subtitle="Suivez et gérez les abonnements de tous les enfants depuis un seul endroit."
        />

        <Button variant="outline" render={<Link to="/subscriptions/plans" />}>
          <Settings2 className="size-4" />
          Gérer les formules d'abonnement
        </Button>
      </div>

      <div className="mb-5">
        <SubscriptionStatistics statistics={statistics} loading={statisticsLoading} />
      </div>

      <Card>
        <CardContent className="flex flex-col gap-4">
          <SubscriptionFilters
            search={searchInput}
            onSearchChange={(value) => {
              setSearchInput(value);
              resetPage();
            }}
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
            startDateFrom={startDateFrom}
            onStartDateFromChange={(value) => {
              setStartDateFrom(value);
              resetPage();
            }}
            startDateTo={startDateTo}
            onStartDateToChange={(value) => {
              setStartDateTo(value);
              resetPage();
            }}
            endDateFrom={endDateFrom}
            onEndDateFromChange={(value) => {
              setEndDateFrom(value);
              resetPage();
            }}
            endDateTo={endDateTo}
            onEndDateToChange={(value) => {
              setEndDateTo(value);
              resetPage();
            }}
            onReset={handleReset}
          />

          {error ? (
            <ErrorState
              title="Impossible de charger les abonnements."
              description={error}
              onRetry={reload}
            />
          ) : isInitialLoad ? (
            <SubscriptionsTableSkeleton rows={pageSize > 8 ? 8 : pageSize} />
          ) : !hasResults ? (
            isFiltered ? (
              <EmptyState icon={Repeat} title="Aucun résultat" description="Modifiez votre recherche ou vos filtres." />
            ) : (
              <EmptyState
                icon={Repeat}
                title="Aucun abonnement enregistré"
                description="Les abonnements assignés aux enfants apparaîtront ici."
              />
            )
          ) : (
            <div className={loading ? "opacity-60 transition-opacity" : "transition-opacity"}>
              <SubscriptionsTable data={data!.items} onViewDetail={setDetailRow} onRenewed={handleRenewed} />
              <SubscriptionPlansPagination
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

      {detailRow ? (
        <SubscriptionRowDetailDialog
          row={detailRow}
          onOpenChange={(open) => {
            if (!open) setDetailRow(null);
          }}
          plansById={plansById}
        />
      ) : null}
    </div>
  );
}
