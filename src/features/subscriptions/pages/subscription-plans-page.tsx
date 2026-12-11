import { useMemo, useState } from "react";
import { Link } from "react-router";
import { ArrowLeft, CreditCard, Plus } from "lucide-react";

import { PageHeader } from "@/components/page-header";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";

import { usePermission } from "@/features/auth/hooks/use-permission";

import { SubscriptionPlansToolbar } from "../components/subscription-plans-toolbar";
import { SubscriptionPlansTable, SubscriptionPlansTableSkeleton } from "../components/subscription-plans-table";
import { SubscriptionPlansPagination } from "../components/subscription-plans-pagination";
import { useDebouncedValue } from "../hooks/use-debounced-value";
import { useSubscriptionPlans } from "../hooks/use-subscription-plans";
import type { SortDirection, SubscriptionPlanSortField, SubscriptionPlansListParams } from "../types/subscription";

const DEFAULT_PAGE_SIZE = 25;
const DEFAULT_SORT_BY: SubscriptionPlanSortField = "title";
const DEFAULT_SORT_DIRECTION: SortDirection = "asc";
const SEARCH_DEBOUNCE_MS = 300;

/**
 * List page for the Subscription Plans module (Phase 10.4) — same
 * shape as `ClassesPage`: search/sort/paginate entirely server-side
 * (rule 44), an "Ajouter un abonnement" entry point, and real
 * "Voir"/"Modifier"/"Supprimer" row actions from the start. Moved from
 * `/subscriptions` to `/subscriptions/plans` in Phase 10.6, once that
 * root route became the new Subscription Monitoring page
 * (`SubscriptionsPage`) — plan template CRUD (rarely used, admin-only)
 * is now one level down, reached via this page's own "Retour aux
 * abonnements" back link.
 */
export function SubscriptionPlansPage() {
  const { manage } = usePermission("SUBSCRIPTIONS");
  const [searchInput, setSearchInput] = useState("");
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);
  const [sortBy, setSortBy] = useState<SubscriptionPlanSortField>(DEFAULT_SORT_BY);
  const [sortDirection, setSortDirection] = useState<SortDirection>(DEFAULT_SORT_DIRECTION);

  const debouncedSearch = useDebouncedValue(searchInput, SEARCH_DEBOUNCE_MS);

  const queryParams = useMemo<SubscriptionPlansListParams>(
    () => ({
      page,
      page_size: pageSize,
      search: debouncedSearch || undefined,
      sort_by: sortBy,
      sort_direction: sortDirection,
    }),
    [page, pageSize, debouncedSearch, sortBy, sortDirection],
  );

  const { data, loading, error, reload } = useSubscriptionPlans(queryParams);

  const isFiltered = debouncedSearch.trim() !== "";
  const hasResults = (data?.items.length ?? 0) > 0;
  const isInitialLoad = loading && data === null;

  function handleSearchChange(value: string) {
    setSearchInput(value);
    setPage(1);
  }

  function handlePageSizeChange(nextPageSize: number) {
    setPageSize(nextPageSize);
    setPage(1);
  }

  function handleSortChange(field: SubscriptionPlanSortField, direction: SortDirection) {
    setSortBy(field);
    setSortDirection(direction);
  }

  return (
    <div>
      <Button variant="ghost" size="sm" className="mb-3" render={<Link to="/subscriptions" />}>
        <ArrowLeft className="size-4" />
        Retour aux abonnements
      </Button>

      <div className="mb-5 flex flex-wrap items-start justify-between gap-3">
        <PageHeader
          title="Formules d'abonnement"
          subtitle="Gérez les formules d'abonnement proposées par votre crèche."
        />

        {manage && (
          <Button variant="default" render={<Link to="/subscriptions/plans/new" />}>
            <Plus className="size-4" />
            Ajouter un abonnement
          </Button>
        )}
      </div>

      <Card>
        <CardContent className="flex flex-col gap-4">
          <SubscriptionPlansToolbar search={searchInput} onSearchChange={handleSearchChange} />

          {error ? (
            <ErrorState
              title="Impossible de charger les abonnements."
              description={error}
              onRetry={reload}
            />
          ) : isInitialLoad ? (
            <SubscriptionPlansTableSkeleton rows={pageSize > 8 ? 8 : pageSize} />
          ) : !hasResults ? (
            isFiltered ? (
              <EmptyState
                icon={CreditCard}
                title="Aucun résultat"
                description="Modifiez votre recherche."
              />
            ) : (
              <EmptyState
                icon={CreditCard}
                title="Aucun abonnement enregistré"
                description="Les abonnements ajoutés apparaîtront ici."
              />
            )
          ) : (
            <div className={loading ? "opacity-60 transition-opacity" : "transition-opacity"}>
              <SubscriptionPlansTable
                data={data!.items}
                sortBy={sortBy}
                sortDirection={sortDirection}
                onSortChange={handleSortChange}
                onDeleted={reload}
              />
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
    </div>
  );
}
