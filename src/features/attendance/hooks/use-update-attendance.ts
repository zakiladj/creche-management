import { useCallback, useState } from "react";

import { updateAttendance as updateAttendanceRequest } from "../api/attendance-api";
import type { AttendanceApiError, ChildAttendanceRow, UpdateAttendanceInput } from "../types/attendance";

interface UseUpdateAttendanceResult {
  updateAttendance: (id: number, input: UpdateAttendanceInput) => Promise<ChildAttendanceRow>;
  loading: boolean;
  error: string | null;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<AttendanceApiError> | undefined;
  if (apiError?.kind === "Validation" && apiError.message) {
    return apiError.message;
  }
  return "Impossible de modifier cette présence.";
}

/** Mutation hook wrapping `updateAttendance` — same shape as `useCreateAttendance`. */
export function useUpdateAttendance(): UseUpdateAttendanceResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const updateAttendance = useCallback(async (id: number, input: UpdateAttendanceInput): Promise<ChildAttendanceRow> => {
    setLoading(true);
    setError(null);

    try {
      const result = await updateAttendanceRequest(id, input);
      setLoading(false);
      return result;
    } catch (err: unknown) {
      console.error("[attendance] update_attendance_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { updateAttendance, loading, error };
}
