import { useCallback, useEffect, useRef, useState } from "react";

import { listScheduleEntries } from "../api/schedule-api";
import { toScheduleErrorMessage } from "../lib/schedule-format";
import type { ListScheduleEntriesInput, ScheduleEntryRow } from "../types/schedule";

interface UseScheduleEntriesResult {
  entries: ScheduleEntryRow[] | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

/** Fetches the selected week's schedule entries for `params` — backs the weekly grid. Race-safe (a stale response for a since-abandoned week can never overwrite a newer one), same pattern every other list hook in this project uses. */
export function useScheduleEntries(params: ListScheduleEntriesInput): UseScheduleEntriesResult {
  const [entries, setEntries] = useState<ScheduleEntryRow[] | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listScheduleEntries(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setEntries(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[scheduling] list_schedule_entries_command failed:", err);
        setError(toScheduleErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { entries, loading, error, reload };
}
