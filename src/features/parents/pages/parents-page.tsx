import { useMemo, useState } from "react";
import { Link } from "react-router";
import { Plus, Users } from "lucide-react";

import { PageHeader } from "@/components/page-header";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";

import { usePermission } from "@/features/auth/hooks/use-permission";

import { ParentsToolbar } from "../components/parents-toolbar";
import { ParentsTable, ParentsTableSkeleton } from "../components/parents-table";
import { ParentsPagination } from "../components/parents-pagination";
import { useParents } from "../hooks/use-parents";
import { useDebouncedValue } from "../hooks/use-debounced-value";
import type { ParentSortField, ParentsListParams, SortDirection } from "../types/parent";

const DEFAULT_PAGE_SIZE = 25;
const DEFAULT_SORT_BY: ParentSortField = "last_name";
const DEFAULT_SORT_DIRECTION: SortDirection = "asc";
const SEARCH_DEBOUNCE_MS = 300;

/**
 * List page (Step 9.6.3) plus a working "Ajouter un parent" entry point
 * (Step 9.6.4), matching `ChildrenPage`'s exact header layout. Row
 * actions in `ParentsTable` remain disabled with a tooltip — creating a
 * parent is wired up, but there is still no `/parents/:id` profile/edit
 * route to navigate those buttons to yet.
 */
export function ParentsPage() {
  const { manage } = usePermission("PARENTS");
  const [searchInput, setSearchInput] = useState("");
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);
  const [sortBy, setSortBy] = useState<ParentSortField>(DEFAULT_SORT_BY);
  const [sortDirection, setSortDirection] = useState<SortDirection>(DEFAULT_SORT_DIRECTION);

  const debouncedSearch = useDebouncedValue(searchInput, SEARCH_DEBOUNCE_MS);

  const queryParams = useMemo<ParentsListParams>(
    () => ({
      page,
      page_size: pageSize,
      search: debouncedSearch || undefined,
      sort_by: sortBy,
      sort_direction: sortDirection,
    }),
    [page, pageSize, debouncedSearch, sortBy, sortDirection],
  );

  const { data, loading, error, reload } = useParents(queryParams);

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

  function handleSortChange(field: ParentSortField, direction: SortDirection) {
    setSortBy(field);
    setSortDirection(direction);
  }

  return (
    <div>
      <div className="mb-5 flex flex-wrap items-start justify-between gap-3">
        <PageHeader
          title="Parents"
          subtitle="Consultez les parents et tuteurs enregistrés dans votre crèche."
        />

        {manage && (
          <Button variant="default" render={<Link to="/parents/new" />}>
            <Plus className="size-4" />
            Ajouter un parent
          </Button>
        )}
      </div>

      <Card>
        <CardContent className="flex flex-col gap-4">
          <ParentsToolbar search={searchInput} onSearchChange={handleSearchChange} />

          {error ? (
            <ErrorState
              title="Impossible de charger les parents."
              description={error}
              onRetry={reload}
            />
          ) : isInitialLoad ? (
            <ParentsTableSkeleton rows={pageSize > 8 ? 8 : pageSize} />
          ) : !hasResults ? (
            isFiltered ? (
              <EmptyState
                icon={Users}
                title="Aucun résultat"
                description="Modifiez votre recherche."
              />
            ) : (
              <EmptyState
                icon={Users}
                title="Aucun parent enregistré"
                description="Les parents ajoutés apparaîtront ici."
              />
            )
          ) : (
            <div className={loading ? "opacity-60 transition-opacity" : "transition-opacity"}>
              <ParentsTable
                data={data!.items}
                sortBy={sortBy}
                sortDirection={sortDirection}
                onSortChange={handleSortChange}
              />
              <ParentsPagination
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
