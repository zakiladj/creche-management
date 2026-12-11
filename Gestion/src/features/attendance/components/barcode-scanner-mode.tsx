import { useEffect, useRef, useState } from "react";
import { CheckCircle2, LogOut, ScanLine } from "lucide-react";

import { Card, CardContent } from "@/components/ui/card";

import { useScanChildBarcode } from "../hooks/use-scan-child-barcode";
import { BARCODE_OUTCOME_LABELS, formatTimeFr } from "../lib/attendance-format";
import type { BarcodeScanResult } from "../types/attendance";

/**
 * A standard USB/Bluetooth barcode scanner emulates a keyboard (HID):
 * it "types" the scanned value followed by Enter into whatever input
 * has focus, far faster than a human types. This component needs no
 * new dependency — it is a focused, invisible input buffering those
 * keystrokes, submitted on Enter (the common case) or, as a fallback
 * for a scanner model that doesn't send Enter, after a short idle
 * pause with a non-trivial buffer.
 */
const IDLE_SUBMIT_MS = 300;
const MIN_IDLE_SUBMIT_LENGTH = 4;

export function BarcodeScannerMode() {
  const [buffer, setBuffer] = useState("");
  const [lastResult, setLastResult] = useState<BarcodeScanResult | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);
  const idleTimerRef = useRef<number | null>(null);
  const { scanChildBarcode, loading, error } = useScanChildBarcode();

  useEffect(() => {
    inputRef.current?.focus();
  }, []);

  function clearIdleTimer() {
    if (idleTimerRef.current !== null) {
      window.clearTimeout(idleTimerRef.current);
      idleTimerRef.current = null;
    }
  }

  async function submit(value: string) {
    const trimmed = value.trim();
    setBuffer("");
    clearIdleTimer();
    if (!trimmed) return;

    try {
      const result = await scanChildBarcode(trimmed);
      setLastResult(result);
    } catch (err) {
      console.error("[attendance] scanChildBarcode failed:", err);
      setLastResult(null);
    } finally {
      inputRef.current?.focus();
    }
  }

  function handleChange(value: string) {
    setBuffer(value);
    clearIdleTimer();
    if (value.trim().length >= MIN_IDLE_SUBMIT_LENGTH) {
      idleTimerRef.current = window.setTimeout(() => void submit(value), IDLE_SUBMIT_MS);
    }
  }

  function handleKeyDown(event: React.KeyboardEvent<HTMLInputElement>) {
    if (event.key === "Enter") {
      event.preventDefault();
      void submit(buffer);
    }
  }

  return (
    <div className="flex flex-col items-center gap-6 py-10">
      <input
        ref={inputRef}
        value={buffer}
        onChange={(event) => handleChange(event.target.value)}
        onKeyDown={handleKeyDown}
        onBlur={() => window.setTimeout(() => inputRef.current?.focus(), 50)}
        className="sr-only"
        aria-label="Scanner le code-barres de l'enfant"
        autoFocus
      />

      <div className="flex flex-col items-center gap-3 text-center">
        <ScanLine className="size-12 text-muted-foreground" />
        <p className="text-lg font-medium text-foreground">
          {loading ? "Scan en cours…" : "Prêt à scanner"}
        </p>
        <p className="max-w-sm text-sm text-muted-foreground">
          Scannez le code-barres de la carte de l'enfant. La présence est enregistrée automatiquement.
        </p>
      </div>

      {lastResult ? (
        <Card className="w-full max-w-sm border-success/40">
          <CardContent className="flex flex-col items-center gap-2 text-center">
            {lastResult.outcome === "CHECKED_OUT" || lastResult.outcome === "ALREADY_CHECKED_OUT" ? (
              <LogOut className="size-8 text-success" />
            ) : (
              <CheckCircle2 className="size-8 text-success" />
            )}
            <p className="text-base font-semibold text-foreground">
              {lastResult.row.child_first_name} {lastResult.row.child_last_name}
            </p>
            <p className="text-sm text-muted-foreground">{lastResult.row.class_name ?? "Aucune classe affectée"}</p>
            <p className="text-sm text-muted-foreground">Heure d'arrivée : {formatTimeFr(lastResult.row.check_in_time)}</p>
            {lastResult.row.check_out_time ? (
              <p className="text-sm text-muted-foreground">Heure de sortie : {formatTimeFr(lastResult.row.check_out_time)}</p>
            ) : null}
            <p className="text-sm font-medium text-success">{BARCODE_OUTCOME_LABELS[lastResult.outcome]}</p>
          </CardContent>
        </Card>
      ) : null}

      {error ? (
        <Card className="w-full max-w-sm border-destructive/40">
          <CardContent className="text-center text-sm text-destructive">{error}</CardContent>
        </Card>
      ) : null}
    </div>
  );
}
