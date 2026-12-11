import { useCallback, useState } from "react";

import { scanChildBarcode as scanChildBarcodeRequest } from "../api/attendance-api";
import type { AttendanceApiError, BarcodeScanResult } from "../types/attendance";

interface UseScanChildBarcodeResult {
  scanChildBarcode: (registrationNumber: string) => Promise<BarcodeScanResult>;
  loading: boolean;
  error: string | null;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<AttendanceApiError> | undefined;
  if (apiError?.kind === "NotFound") {
    return "Aucun enfant ne correspond à ce code-barres.";
  }
  if (apiError?.kind === "Validation" && apiError.message) {
    return apiError.message;
  }
  return "Impossible d'enregistrer ce scan.";
}

/** Mutation hook wrapping `scanChildBarcode` — same shape as `useCreateAttendance`. */
export function useScanChildBarcode(): UseScanChildBarcodeResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const scanChildBarcode = useCallback(async (registrationNumber: string): Promise<BarcodeScanResult> => {
    setLoading(true);
    setError(null);

    try {
      const result = await scanChildBarcodeRequest(registrationNumber);
      setLoading(false);
      return result;
    } catch (err: unknown) {
      console.error("[attendance] scan_child_barcode_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { scanChildBarcode, loading, error };
}
