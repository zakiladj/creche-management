import { useCallback, useEffect, useRef, useState } from "react";

import { getChildAttendanceHistory } from "../api/attendance-api";
import type { AttendanceApiError, AttendanceRecord } from "../types/attendance";

interface UseChildAttendanceHistoryResult {
  history: AttendanceRecord[];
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

/** Every attendance record a child has ever had, most recent first — powers the per-child history dialog. `childId: null` means "no child selected yet" (nothing fetched). */
export function useChildAttendanceHistory(childId: number | null): UseChildAttendanceHistoryResult {
  const [history, setHistory] = useState<AttendanceRecord[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    if (childId === null) {
      setHistory([]);
      setLoading(false);
      setError(null);
      return;
    }

    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getChildAttendanceHistory(childId)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setHistory(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[attendance] get_child_attendance_history_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [childId, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { history, loading, error, reload };
}
