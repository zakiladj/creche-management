import { useEffect, useMemo, useState } from "react";
import { RotateCw } from "lucide-react";

import { Button } from "@/components/ui/button";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { PageHeader } from "@/components/page-header";
import { listUsers } from "@/features/users/api/users-api";
import type { UserWithPermissions } from "@/features/users/types/user";

import { ALL, AuditFilters, type ActionFilterValue, type ModuleFilterValue, type UserFilterValue } from "../components/audit-filters";
import { AuditPagination } from "../components/audit-pagination";
import { AuditTable, AuditTableSkeleton } from "../components/audit-table";
import { useAuditLogs } from "../hooks/use-audit-logs";
import { useDebouncedValue } from "../hooks/use-debounced-value";
import type { ListAuditLogsInput } from "../types/audit";

const DEFAULT_PAGE_SIZE = 50;
const SEARCH_DEBOUNCE_MS = 300;

/**
 * "Historique des activités" — Admin-only (the route itself is
 * wrapped in `<RequireAdmin>` in `App.tsx`; the backend's own
 * `audit_service::list_audit_logs` independently requires
 * `auth::require_admin` regardless of what the frontend does). Every
 * filter/sort/pagination dimension is resolved server-side (rule 44)
 * — this page never loads the full history and filters in React.
 * Manual "Actualiser" only — no polling, no background refresh.
 */
export function AuditLogPage() {
  const [search, setSearch] = useState("");
  const [userId, setUserId] = useState<UserFilterValue>(ALL);
  const [module, setModule] = useState<ModuleFilterValue>(ALL);
  const [action, setAction] = useState<ActionFilterValue>(ALL);
  const [dateFrom, setDateFrom] = useState("");
  const [dateTo, setDateTo] = useState("");
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);
  const [users, setUsers] = useState<UserWithPermissions[]>([]);

  const debouncedSearch = useDebouncedValue(search, SEARCH_DEBOUNCE_MS);

  useEffect(() => {
    listUsers()
      .then(setUsers)
      .catch((err: unknown) => console.error("[audit] list_users_command failed:", err));
  }, []);

  const queryParams = useMemo<ListAuditLogsInput>(
    () => ({
      user_id: userId === ALL ? undefined : userId,
      module: module === ALL ? undefined : module,
      action: action === ALL ? undefined : action,
      date_from: dateFrom || undefined,
      date_to: dateTo || undefined,
      search: debouncedSearch || undefined,
      page,
      page_size: pageSize,
    }),
    [userId, module, action, dateFrom, dateTo, debouncedSearch, page, pageSize],
  );

  const { data, loading, error, reload } = useAuditLogs(queryParams);

  function handleReset() {
    setSearch("");
    setUserId(ALL);
    setModule(ALL);
    setAction(ALL);
    setDateFrom("");
    setDateTo("");
    setPage(1);
  }

  function withPageReset<Value>(setter: (value: Value) => void): (value: Value) => void {
    return (value) => {
      setter(value);
      setPage(1);
    };
  }

  const isInitialLoad = loading && data === null;
  const hasResults = (data?.items.length ?? 0) > 0;

  return (
    <div>
      <div className="mb-5 flex flex-wrap items-start justify-between gap-3">
        <PageHeader title="Historique des activités" subtitle="Consultez qui a effectué chaque opération importante, et quand." />
        <Button variant="outline" onClick={reload} disabled={loading}>
          <RotateCw className="size-4" />
          Actualiser
        </Button>
      </div>

      <div className="mb-5">
        <AuditFilters
          users={users}
          search={search}
          onSearchChange={withPageReset(setSearch)}
          userId={userId}
          onUserIdChange={withPageReset(setUserId)}
          module={module}
          onModuleChange={withPageReset(setModule)}
          action={action}
          onActionChange={withPageReset(setAction)}
          dateFrom={dateFrom}
          onDateFromChange={withPageReset(setDateFrom)}
          dateTo={dateTo}
          onDateToChange={withPageReset(setDateTo)}
          onReset={handleReset}
        />
      </div>

      {error ? (
        <ErrorState title="Impossible de charger l'historique." description={error} onRetry={reload} />
      ) : isInitialLoad ? (
        <AuditTableSkeleton />
      ) : !hasResults ? (
        <EmptyState title="Aucune activité trouvée" description="Aucune entrée ne correspond aux filtres sélectionnés." />
      ) : (
        <div className="flex flex-col gap-3">
          <AuditTable entries={data!.items} />
          <AuditPagination page={data!.page} pageSize={data!.page_size} totalItems={data!.total_items} totalPages={data!.total_pages} onPageChange={setPage} onPageSizeChange={(value) => { setPageSize(value); setPage(1); }} />
        </div>
      )}
    </div>
  );
}
