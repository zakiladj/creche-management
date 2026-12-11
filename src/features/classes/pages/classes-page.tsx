import { useMemo, useState } from "react";
import { Link } from "react-router";
import { Plus, School } from "lucide-react";

import { PageHeader } from "@/components/page-header";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";

import { usePermission } from "@/features/auth/hooks/use-permission";

import { ClassesToolbar } from "../components/classes-toolbar";
import { ClassesTable, ClassesTableSkeleton } from "../components/classes-table";
import { ClassesPagination } from "../components/classes-pagination";
import { useClasses } from "../hooks/use-classes";
import { useDebouncedValue } from "../hooks/use-debounced-value";
import { useTeachersLookup } from "../hooks/use-teachers-lookup";
import type { ClassesListParams, ClassSortField, SortDirection } from "../types/class";

const DEFAULT_PAGE_SIZE = 25;
const DEFAULT_SORT_BY: ClassSortField = "name";
const DEFAULT_SORT_DIRECTION: SortDirection = "asc";
const SEARCH_DEBOUNCE_MS = 300;

/**
 * List page for the Classes/Groups module (Phase 10.2) — same shape as
 * `EmployeesPage`: search/sort/paginate entirely server-side (rule 44),
 * an "Ajouter une classe" entry point, and real "Voir"/"Modifier" row
 * actions from the start. `useTeachersLookup` resolves each row's
 * `teacher_id` to a display name.
 */
export function ClassesPage() {
  const { manage } = usePermission("CLASSES");
  const [searchInput, setSearchInput] = useState("");
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);
  const [sortBy, setSortBy] = useState<ClassSortField>(DEFAULT_SORT_BY);
  const [sortDirection, setSortDirection] = useState<SortDirection>(DEFAULT_SORT_DIRECTION);

  const debouncedSearch = useDebouncedValue(searchInput, SEARCH_DEBOUNCE_MS);

  const queryParams = useMemo<ClassesListParams>(
    () => ({
      page,
      page_size: pageSize,
      search: debouncedSearch || undefined,
      sort_by: sortBy,
      sort_direction: sortDirection,
    }),
    [page, pageSize, debouncedSearch, sortBy, sortDirection],
  );

  const { data, loading, error, reload } = useClasses(queryParams);
  const { teachersById } = useTeachersLookup();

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

  function handleSortChange(field: ClassSortField, direction: SortDirection) {
    setSortBy(field);
    setSortDirection(direction);
  }

  return (
    <div>
      <div className="mb-5 flex flex-wrap items-start justify-between gap-3">
        <PageHeader
          title="Classes"
          subtitle="Gérez les classes et groupes de votre crèche."
        />

        {manage && (
          <Button variant="default" render={<Link to="/groups/new" />}>
            <Plus className="size-4" />
            Ajouter une classe
          </Button>
        )}
      </div>

      <Card>
        <CardContent className="flex flex-col gap-4">
          <ClassesToolbar search={searchInput} onSearchChange={handleSearchChange} />

          {error ? (
            <ErrorState
              title="Impossible de charger les classes."
              description={error}
              onRetry={reload}
            />
          ) : isInitialLoad ? (
            <ClassesTableSkeleton rows={pageSize > 8 ? 8 : pageSize} />
          ) : !hasResults ? (
            isFiltered ? (
              <EmptyState
                icon={School}
                title="Aucun résultat"
                description="Modifiez votre recherche."
              />
            ) : (
              <EmptyState
                icon={School}
                title="Aucune classe enregistrée"
                description="Les classes ajoutées apparaîtront ici."
              />
            )
          ) : (
            <div className={loading ? "opacity-60 transition-opacity" : "transition-opacity"}>
              <ClassesTable
                data={data!.items}
                teachersById={teachersById}
                sortBy={sortBy}
                sortDirection={sortDirection}
                onSortChange={handleSortChange}
              />
              <ClassesPagination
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
