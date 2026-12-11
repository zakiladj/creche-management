import { useCallback, useEffect, useRef, useState } from "react";

import { listAttendance } from "../api/attendance-api";
import type { AttendanceApiError, AttendanceListParams, ChildAttendanceRow, PagedResult } from "../types/attendance";

interface UseAttendanceListResult {
  data: PagedResult<ChildAttendanceRow> | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<AttendanceApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches one page of attendance records for `params` — same race-safe
 * shape as `useFinancialTransactions`. Used both by the History page's
 * own filters/pagination and by the Manual Attendance page's "load
 * today's already-marked records for this class" fetch.
 */
export function useAttendanceList(params: AttendanceListParams): UseAttendanceListResult {
  const [data, setData] = useState<PagedResult<ChildAttendanceRow> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listAttendance(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[attendance] list_attendance_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, loading, error, reload };
}
