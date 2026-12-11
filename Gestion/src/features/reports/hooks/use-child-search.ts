import { useEffect, useRef, useState } from "react";

import { listChildren } from "@/features/children/api/children-api";
import type { Child, ChildApiError } from "@/features/children/types/child";

/** A short results list is enough for a search-as-you-type picker — never the full children table. */
const SEARCH_RESULTS_PAGE_SIZE = 10;

interface UseChildSearchResult {
  results: Child[];
  loading: boolean;
  error: string | null;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ChildApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Search-as-you-type child lookup for the Child Attendance Report's
 * own picker. Calls the *existing* `listChildren` from the Children
 * feature's own API module directly with its `search` param (rule 44
 * — database-side, never a client-side filter over the full table) —
 * the same precedented cross-feature import `useClassesForSelection`
 * already established. An empty/blank `search` yields no results
 * (never the full children list) so an admin always types something
 * meaningful before seeing matches.
 */
export function useChildSearch(search: string): UseChildSearchResult {
  const [results, setResults] = useState<Child[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);

  useEffect(() => {
    const trimmed = search.trim();
    if (trimmed === "") {
      setResults([]);
      setLoading(false);
      setError(null);
      return;
    }

    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listChildren({ search: trimmed, page: 1, page_size: SEARCH_RESULTS_PAGE_SIZE, sort_by: "last_name", sort_direction: "asc" })
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setResults(result.items);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[reports] list_children (child search) failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [search]);

  return { results, loading, error };
}
