import { useMemo, useState } from "react";
import { Link } from "react-router";
import { Baby, Plus } from "lucide-react";

import { PageHeader } from "@/components/page-header";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";

import { usePermission } from "@/features/auth/hooks/use-permission";

import { ChildrenToolbar, ALL_STATUSES, type StatusFilterValue } from "../components/children-toolbar";
import { ChildrenTable, ChildrenTableSkeleton } from "../components/children-table";
import { ChildrenPagination } from "../components/children-pagination";
import { useChildrenList } from "../hooks/use-children-list";
import { useDebouncedValue } from "../hooks/use-debounced-value";
import type { ChildSortField, ChildrenListParams, SortDirection } from "../types/child";

const DEFAULT_PAGE_SIZE = 25;
const DEFAULT_SORT_BY: ChildSortField = "last_name";
const DEFAULT_SORT_DIRECTION: SortDirection = "asc";
const SEARCH_DEBOUNCE_MS = 300;

export function ChildrenPage() {
  const { manage } = usePermission("CHILDREN");
  const [searchInput, setSearchInput] = useState("");
  const [status, setStatus] = useState<StatusFilterValue>(ALL_STATUSES);
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);
  const [sortBy, setSortBy] = useState<ChildSortField>(DEFAULT_SORT_BY);
  const [sortDirection, setSortDirection] = useState<SortDirection>(DEFAULT_SORT_DIRECTION);

  const debouncedSearch = useDebouncedValue(searchInput, SEARCH_DEBOUNCE_MS);

  const queryParams = useMemo<ChildrenListParams>(
    () => ({
      page,
      page_size: pageSize,
      search: debouncedSearch || undefined,
      status: status === ALL_STATUSES ? undefined : status,
      sort_by: sortBy,
      sort_direction: sortDirection,
    }),
    [page, pageSize, debouncedSearch, status, sortBy, sortDirection],
  );

  const { data, loading, error, reload } = useChildrenList(queryParams);

  const isFiltered = debouncedSearch.trim() !== "" || status !== ALL_STATUSES;
  const hasResults = (data?.items.length ?? 0) > 0;
  const isInitialLoad = loading && data === null;

  function handleSearchChange(value: string) {
    setSearchInput(value);
    setPage(1);
  }

  function handleStatusChange(value: StatusFilterValue) {
    setStatus(value);
    setPage(1);
  }

  function handlePageSizeChange(nextPageSize: number) {
    setPageSize(nextPageSize);
    setPage(1);
  }

  function handleSortChange(field: ChildSortField, direction: SortDirection) {
    setSortBy(field);
    setSortDirection(direction);
  }

  return (
    <div>
      <div className="mb-5 flex flex-wrap items-start justify-between gap-3">
        <PageHeader
          title="Enfants"
          subtitle="Gérez les enfants inscrits dans votre crèche."
        />

        {manage && (
          <Button variant="default" render={<Link to="/children/new" />}>
            <Plus className="size-4" />
            Ajouter un enfant
          </Button>
        )}
      </div>

      <Card>
        <CardContent className="flex flex-col gap-4">
          <ChildrenToolbar
            search={searchInput}
            onSearchChange={handleSearchChange}
            status={status}
            onStatusChange={handleStatusChange}
          />

          {error ? (
            <ErrorState
              title="Impossible de charger les enfants."
              description={error}
              onRetry={reload}
            />
          ) : isInitialLoad ? (
            <ChildrenTableSkeleton rows={pageSize > 8 ? 8 : pageSize} />
          ) : !hasResults ? (
            isFiltered ? (
              <EmptyState
                icon={Baby}
                title="Aucun résultat"
                description="Modifiez votre recherche ou vos filtres."
              />
            ) : (
              <EmptyState
                icon={Baby}
                title="Aucun enfant enregistré"
                description="Les enfants ajoutés apparaîtront ici."
              />
            )
          ) : (
            <div className={loading ? "opacity-60 transition-opacity" : "transition-opacity"}>
              <ChildrenTable
                data={data!.items}
                sortBy={sortBy}
                sortDirection={sortDirection}
                onSortChange={handleSortChange}
              />
              <ChildrenPagination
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
