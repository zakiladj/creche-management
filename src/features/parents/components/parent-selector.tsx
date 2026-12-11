import { useMemo, useState } from "react";
import { Loader2, UserCheck, Users } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

import { ParentsPagination } from "./parents-pagination";
import { ParentsToolbar } from "./parents-toolbar";
import { useAddParentToChild } from "../hooks/use-add-parent-to-child";
import { useDebouncedValue } from "../hooks/use-debounced-value";
import { useParents } from "../hooks/use-parents";
import type { ChildParent, ParentRelation } from "../types/child-parent";
import type { Parent, ParentApiError, ParentsListParams } from "../types/parent";

const DEFAULT_PAGE_SIZE = 25;
const SEARCH_DEBOUNCE_MS = 300;

interface ParentSelectorProps {
  childId: number;
  relation: ParentRelation;
  /** Called once `child_id`/`parent_id`/`relation` has been linked successfully. */
  onAssociated: (link: ChildParent) => void;
  /**
   * Optional (Step 9.7.3): hides this parent id from the list — used by
   * `ReplaceParentDialog` so the currently-linked father/mother can't be
   * "replaced" by themselves (which would otherwise fail against the
   * `UNIQUE(child_id, parent_id, relation)` constraint with a generic
   * error). Filtering happens client-side on the already-fetched page,
   * so on the rare page that contains the excluded parent, that page
   * may legitimately show one row fewer than `page_size` — a cosmetic
   * tradeoff preferred over a backend change for this one caller.
   */
  excludeParentId?: number;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ParentApiError> | undefined;
  if (apiError?.kind === "Validation" && apiError.message) {
    return apiError.message;
  }
  return "Impossible d'associer ce parent.";
}

/**
 * Reusable "pick an existing Parent" component (Step 9.7.2, extended by
 * Step 9.7.3's `excludeParentId`). Search + paginated table (reusing
 * `ParentsToolbar`/`ParentsPagination`/`useParents` unchanged — no API
 * logic duplicated) with an "Associer" button per row that links the
 * picked parent to `childId` as `relation` via `useAddParentToChild`.
 * **Never creates or modifies a `Parent` row** — only ever inserts one
 * `child_parents` link (or surfaces a clean error, e.g. if that exact
 * child/parent/relation triple already exists). Consumed directly by
 * `AddParentDialog` (no exclusion — nothing linked yet) and by
 * `ReplaceParentDialog` (excludes the parent currently holding that
 * relation).
 */
export function ParentSelector({ childId, relation, onAssociated, excludeParentId }: ParentSelectorProps) {
  const [searchInput, setSearchInput] = useState("");
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);
  const [associatingId, setAssociatingId] = useState<number | null>(null);

  const debouncedSearch = useDebouncedValue(searchInput, SEARCH_DEBOUNCE_MS);
  const { addParentToChild } = useAddParentToChild();

  const queryParams = useMemo<ParentsListParams>(
    () => ({
      page,
      page_size: pageSize,
      search: debouncedSearch || undefined,
      sort_by: "last_name",
      sort_direction: "asc",
    }),
    [page, pageSize, debouncedSearch],
  );

  const { data, loading, error, reload } = useParents(queryParams);

  const visibleItems = useMemo(
    () => (data ? data.items.filter((parent) => parent.id !== excludeParentId) : []),
    [data, excludeParentId],
  );

  const isFiltered = debouncedSearch.trim() !== "";
  const hasResults = visibleItems.length > 0;
  const isInitialLoad = loading && data === null;

  function handleSearchChange(value: string) {
    setSearchInput(value);
    setPage(1);
  }

  function handlePageSizeChange(nextPageSize: number) {
    setPageSize(nextPageSize);
    setPage(1);
  }

  async function handleAssociate(parent: Parent) {
    if (associatingId !== null) return; // one association in flight at a time
    setAssociatingId(parent.id);
    try {
      const link = await addParentToChild({ child_id: childId, parent_id: parent.id, relation });
      onAssociated(link);
    } catch (err) {
      console.error("[parents] add_parent_to_child_command failed:", err);
      toast.error(toErrorMessage(err));
    } finally {
      setAssociatingId(null);
    }
  }

  return (
    <div className="flex flex-col gap-3">
      <ParentsToolbar search={searchInput} onSearchChange={handleSearchChange} />

      {error ? (
        <ErrorState title="Impossible de charger les parents." description={error} onRetry={reload} />
      ) : isInitialLoad ? (
        <div className="flex flex-col gap-2">
          {Array.from({ length: 4 }, (_, index) => (
            <Skeleton key={index} className="h-9 w-full" />
          ))}
        </div>
      ) : !hasResults ? (
        isFiltered ? (
          <EmptyState icon={Users} title="Aucun résultat" description="Modifiez votre recherche." />
        ) : (
          <EmptyState
            icon={Users}
            title="Aucun parent enregistré"
            description="Créez d'abord un parent pour pouvoir l'associer à un enfant."
          />
        )
      ) : (
        <div className="max-h-72 overflow-auto rounded-md border border-border">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Nom</TableHead>
                <TableHead>Prénom</TableHead>
                <TableHead>Téléphone</TableHead>
                <TableHead>Email</TableHead>
                <TableHead>Profession</TableHead>
                <TableHead className="text-right">Action</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {visibleItems.map((parent) => (
                <TableRow key={parent.id}>
                  <TableCell className="font-medium text-foreground">{parent.last_name}</TableCell>
                  <TableCell>{parent.first_name}</TableCell>
                  <TableCell className="whitespace-nowrap">{parent.phone}</TableCell>
                  <TableCell>{parent.email ?? <span className="text-muted-foreground">—</span>}</TableCell>
                  <TableCell>{parent.profession ?? <span className="text-muted-foreground">—</span>}</TableCell>
                  <TableCell className="text-right whitespace-nowrap">
                    <Button
                      variant="default"
                      size="sm"
                      disabled={associatingId !== null}
                      onClick={() => void handleAssociate(parent)}
                      aria-label={`Associer ${parent.first_name} ${parent.last_name}`}
                    >
                      {associatingId === parent.id ? (
                        <Loader2 className="size-3.5 animate-spin" />
                      ) : (
                        <UserCheck className="size-3.5" />
                      )}
                      Associer
                    </Button>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </div>
      )}

      {hasResults && !isInitialLoad && !error ? (
        <ParentsPagination
          page={data!.page}
          pageSize={data!.page_size}
          totalItems={data!.total_items}
          totalPages={data!.total_pages}
          onPageChange={setPage}
          onPageSizeChange={handlePageSizeChange}
        />
      ) : null}
    </div>
  );
}
