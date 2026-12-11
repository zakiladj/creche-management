import { useCallback, useState } from "react";

import { createAttendance as createAttendanceRequest } from "../api/attendance-api";
import type { AttendanceApiError, ChildAttendanceRow, CreateAttendanceInput } from "../types/attendance";

interface UseCreateAttendanceResult {
  createAttendance: (input: CreateAttendanceInput) => Promise<ChildAttendanceRow>;
  loading: boolean;
  error: string | null;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<AttendanceApiError> | undefined;
  if (apiError?.kind === "Validation" && apiError.message) {
    return apiError.message;
  }
  return "Impossible d'enregistrer cette présence.";
}

/** Mutation hook wrapping `createAttendance` — same shape as `useRegisterSubscriptionPayment`: local `loading`/`error` state only, error re-thrown so the caller can still `await`/`catch` it directly. */
export function useCreateAttendance(): UseCreateAttendanceResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const createAttendance = useCallback(async (input: CreateAttendanceInput): Promise<ChildAttendanceRow> => {
    setLoading(true);
    setError(null);

    try {
      const result = await createAttendanceRequest(input);
      setLoading(false);
      return result;
    } catch (err: unknown) {
      console.error("[attendance] create_attendance_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { createAttendance, loading, error };
}
