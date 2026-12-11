import { useCallback, useEffect, useRef, useState } from "react";

import { listAttendanceReport } from "../api/reports-api";
import type { AttendanceReportListInput, AttendanceReportRow, PagedResult, ReportApiError } from "../types/report";

interface UseAttendanceReportListResult {
  data: PagedResult<AttendanceReportRow> | null;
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

/** Fetches one page of attendance report rows for `params` — backs every report's own paginated detail table. */
export function useAttendanceReportList(params: AttendanceReportListInput): UseAttendanceReportListResult {
  const [data, setData] = useState<PagedResult<AttendanceReportRow> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listAttendanceReport(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[reports] list_attendance_report_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, loading, error, reload };
}
