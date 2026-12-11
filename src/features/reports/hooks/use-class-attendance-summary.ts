import { useCallback, useEffect, useRef, useState } from "react";

import { getClassAttendanceSummary } from "../api/reports-api";
import type { ClassAttendanceSummary, ClassAttendanceSummaryInput, ReportApiError } from "../types/report";

interface UseClassAttendanceSummaryResult {
  summary: ClassAttendanceSummary | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ReportApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/** Fetches the Class Attendance Report's summary. `params: null` means "no class selected yet" (nothing fetched). */
export function useClassAttendanceSummary(params: ClassAttendanceSummaryInput | null): UseClassAttendanceSummaryResult {
  const [summary, setSummary] = useState<ClassAttendanceSummary | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    if (params === null) {
      setSummary(null);
      setLoading(false);
      setError(null);
      return;
    }

    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getClassAttendanceSummary(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setSummary(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[reports] get_class_attendance_summary_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { summary, loading, error, reload };
}
