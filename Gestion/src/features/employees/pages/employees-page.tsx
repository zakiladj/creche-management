import { useMemo, useState } from "react";
import { Link } from "react-router";
import { Plus, UserRoundCog } from "lucide-react";

import { PageHeader } from "@/components/page-header";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";

import { usePermission } from "@/features/auth/hooks/use-permission";

import {
  ALL_STATUSES,
  ALL_TYPES,
  EmployeesToolbar,
  type EmployeeStatusFilterValue,
  type EmployeeTypeFilterValue,
} from "../components/employees-toolbar";
import { EmployeesTable, EmployeesTableSkeleton } from "../components/employees-table";
import { EmployeesPagination } from "../components/employees-pagination";
import { useEmployees } from "../hooks/use-employees";
import { useDebouncedValue } from "../hooks/use-debounced-value";
import type { EmployeeSortField, EmployeesListParams, SortDirection } from "../types/employee";

const DEFAULT_PAGE_SIZE = 25;
const DEFAULT_SORT_BY: EmployeeSortField = "last_name";
const DEFAULT_SORT_DIRECTION: SortDirection = "asc";
const SEARCH_DEBOUNCE_MS = 300;

/**
 * List page for the Employees module (Phase 10.1, extended in Phase
 * 10.1.1 with type/status filters) — same shape as `ParentsPage`:
 * search/sort/paginate/filter entirely server-side (rule 44), an
 * "Ajouter un employé" entry point to `NewEmployeePage`, and real
 * "Voir"/"Modifier" row actions from the start (unlike the Parents
 * module's own phased rollout). The type + status filters together let
 * a user do exactly this phase's own worked example: "show only active
 * teachers" — the same `employee_type`/`status` combination a future
 * Class module's own lookup will use server-side.
 */
export function EmployeesPage() {
  const { manage } = usePermission("EMPLOYEES");
  const [searchInput, setSearchInput] = useState("");
  const [employeeType, setEmployeeType] = useState<EmployeeTypeFilterValue>(ALL_TYPES);
  const [status, setStatus] = useState<EmployeeStatusFilterValue>(ALL_STATUSES);
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);
  const [sortBy, setSortBy] = useState<EmployeeSortField>(DEFAULT_SORT_BY);
  const [sortDirection, setSortDirection] = useState<SortDirection>(DEFAULT_SORT_DIRECTION);

  const debouncedSearch = useDebouncedValue(searchInput, SEARCH_DEBOUNCE_MS);

  const queryParams = useMemo<EmployeesListParams>(
    () => ({
      page,
      page_size: pageSize,
      search: debouncedSearch || undefined,
      employee_type: employeeType === ALL_TYPES ? undefined : employeeType,
      status: status === ALL_STATUSES ? undefined : status,
      sort_by: sortBy,
      sort_direction: sortDirection,
    }),
    [page, pageSize, debouncedSearch, employeeType, status, sortBy, sortDirection],
  );

  const { data, loading, error, reload } = useEmployees(queryParams);

  const isFiltered = debouncedSearch.trim() !== "" || employeeType !== ALL_TYPES || status !== ALL_STATUSES;
  const hasResults = (data?.items.length ?? 0) > 0;
  const isInitialLoad = loading && data === null;

  function handleSearchChange(value: string) {
    setSearchInput(value);
    setPage(1);
  }

  function handleEmployeeTypeChange(value: EmployeeTypeFilterValue) {
    setEmployeeType(value);
    setPage(1);
  }

  function handleStatusChange(value: EmployeeStatusFilterValue) {
    setStatus(value);
    setPage(1);
  }

  function handlePageSizeChange(nextPageSize: number) {
    setPageSize(nextPageSize);
    setPage(1);
  }

  function handleSortChange(field: EmployeeSortField, direction: SortDirection) {
    setSortBy(field);
    setSortDirection(direction);
  }

  return (
    <div>
      <div className="mb-5 flex flex-wrap items-start justify-between gap-3">
        <PageHeader
          title="Employés"
          subtitle="Gérez le personnel de votre crèche : enseignants, accueil, aides, entretien et direction."
        />

        {manage && (
          <Button variant="default" render={<Link to="/employees/new" />}>
            <Plus className="size-4" />
            Ajouter un employé
          </Button>
        )}
      </div>

      <Card>
        <CardContent className="flex flex-col gap-4">
          <EmployeesToolbar
            search={searchInput}
            onSearchChange={handleSearchChange}
            employeeType={employeeType}
            onEmployeeTypeChange={handleEmployeeTypeChange}
            status={status}
            onStatusChange={handleStatusChange}
          />

          {error ? (
            <ErrorState
              title="Impossible de charger les employés."
              description={error}
              onRetry={reload}
            />
          ) : isInitialLoad ? (
            <EmployeesTableSkeleton rows={pageSize > 8 ? 8 : pageSize} />
          ) : !hasResults ? (
            isFiltered ? (
              <EmptyState
                icon={UserRoundCog}
                title="Aucun résultat"
                description="Modifiez votre recherche ou vos filtres."
              />
            ) : (
              <EmptyState
                icon={UserRoundCog}
                title="Aucun employé enregistré"
                description="Les employés ajoutés apparaîtront ici."
              />
            )
          ) : (
            <div className={loading ? "opacity-60 transition-opacity" : "transition-opacity"}>
              <EmployeesTable
                data={data!.items}
                sortBy={sortBy}
                sortDirection={sortDirection}
                onSortChange={handleSortChange}
              />
              <EmployeesPagination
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
