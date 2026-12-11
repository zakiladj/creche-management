import { useRef, useState } from "react";
import { AlertTriangle, FileSearch, Loader2, RotateCcw } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

import { selectBackupArchiveFile } from "../api/backup-api";
import { useRestoreBackup } from "../hooks/use-restore-backup";
import { formatBackupTimestampFr, formatBytesFr } from "../lib/backup-format";
import type { BackupApiError, BackupVerificationReport } from "../types/backup";

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<BackupApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

interface RestoreBackupDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

type Step = "pick" | "reviewing" | "confirm" | "staged";

/**
 * "Restaurer une sauvegarde" (Phase 17) — a deliberately linear,
 * multi-step, explicitly-confirmed flow, never a single click:
 *
 * 1. **pick** — native file picker selects a `.zip` archive, which is
 *    immediately read and hash-verified (`verify`) — nothing on disk
 *    changes yet.
 * 2. **reviewing** → **confirm** — the verification report (created
 *    date, file count/size, any problems found) is shown, followed by
 *    an explicit "this will replace all current data" warning the
 *    user must separately confirm.
 * 3. **staged** — only after that confirmation does `stage` actually
 *    extract the archive into a staging area and write the pending
 *    -restore marker; the live database/files are still completely
 *    untouched at this point. A final, separate "Redémarrer
 *    maintenant" click is required to actually activate it (on the
 *    next application startup, before any database connection is
 *    open again — never while this dialog, or the application
 *    generally, is still running against the live data).
 */
export function RestoreBackupDialog({ open, onOpenChange }: RestoreBackupDialogProps) {
  const { verify, stage, restart, staging, error } = useRestoreBackup();
  const [step, setStep] = useState<Step>("pick");
  const [archivePath, setArchivePath] = useState<string | null>(null);
  const [report, setReport] = useState<BackupVerificationReport | null>(null);
  const [restarting, setRestarting] = useState(false);
  // Covers the *entire* "open the native picker, then verify" sequence
  // (unlike `useRestoreBackup`'s own `verifying`, which only covers the
  // backend call) — there was previously no busy state at all tied to
  // the file-picker-open step itself, so a user could click "Choisir
  // et vérifier" again while a native dialog was already open,
  // launching a second, concurrent one. Reset in every exit path
  // (`finally`) so it can never stay stuck "true" (Restore Intermittent
  // Failure investigation, 2026-10-12).
  const [picking, setPicking] = useState(false);
  // Invalidates a pick/verify response that resolves *after* the
  // dialog was reset (closed and reopened, or a later attempt
  // started) — the same stale-request-id guard `useDashboardStats`
  // already uses, applied here so a slow or abandoned native dialog
  // call can never apply its result to a dialog the user has since
  // moved on from.
  const pickRequestId = useRef(0);

  function reset() {
    pickRequestId.current += 1;
    setStep("pick");
    setArchivePath(null);
    setReport(null);
    setPicking(false);
  }

  function handleOpenChange(nextOpen: boolean) {
    onOpenChange(nextOpen);
    if (!nextOpen) reset();
  }

  async function handlePickAndVerify() {
    if (picking) return;
    const requestId = ++pickRequestId.current;
    setPicking(true);
    try {
      const picked = await selectBackupArchiveFile();
      if (requestId !== pickRequestId.current) return;
      if (picked === null) return;
      setArchivePath(picked);
      const result = await verify(picked);
      if (requestId !== pickRequestId.current) return;
      setReport(result);
      setStep("reviewing");
    } catch (err) {
      if (requestId !== pickRequestId.current) return;
      console.error("[backup] verify failed:", err);
      toast.error(toErrorMessage(err));
    } finally {
      if (requestId === pickRequestId.current) setPicking(false);
    }
  }

  async function handleStage() {
    if (!archivePath) return;
    try {
      await stage(archivePath);
      setStep("staged");
    } catch (err) {
      console.error("[backup] stage failed:", err);
      toast.error(toErrorMessage(err));
    }
  }

  async function handleRestartNow() {
    setRestarting(true);
    try {
      await restart();
      // A successful call never returns — the process restarts.
    } catch (err) {
      console.error("[backup] restart failed:", err);
      toast.error(toErrorMessage(err));
      setRestarting(false);
    }
  }

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Restaurer une sauvegarde</DialogTitle>
          <DialogDescription>
            {step === "pick" && "Sélectionnez un fichier de sauvegarde (.zip) à vérifier avant toute restauration."}
            {step === "reviewing" && "Vérifiez le contenu de la sauvegarde avant de continuer."}
            {step === "confirm" && "Cette action remplacera toutes les données actuelles de l'application."}
            {step === "staged" && "La restauration est prête. Redémarrez l'application pour l'appliquer."}
          </DialogDescription>
        </DialogHeader>

        <div className="flex flex-col gap-4">
          {step === "pick" ? (
            <p className="text-sm text-muted-foreground">
              Le fichier sera lu et vérifié (intégrité et somme de contrôle de chaque élément) avant qu'aucune donnée ne soit modifiée.
            </p>
          ) : null}

          {(step === "reviewing" || step === "confirm") && report ? (
            <div className="flex flex-col gap-3 rounded-md border border-border p-3">
              <div className="grid grid-cols-2 gap-2 text-sm">
                <span className="text-muted-foreground">Créée le</span>
                <span className="text-foreground">{formatBackupTimestampFr(report.manifest.created_at)}</span>
                <span className="text-muted-foreground">Fichiers inclus</span>
                <span className="text-foreground">{report.manifest.entries.length}</span>
                <span className="text-muted-foreground">Taille totale</span>
                <span className="text-foreground">{formatBytesFr(report.total_size)}</span>
                <span className="text-muted-foreground">Version de l'application</span>
                <span className="text-foreground">{report.manifest.app_version}</span>
              </div>
              {report.ok ? (
                <p className="text-sm text-success">La sauvegarde est valide et complète.</p>
              ) : (
                <div className="flex flex-col gap-1">
                  <p className="text-sm font-medium text-destructive">Cette sauvegarde contient des erreurs :</p>
                  <ul className="list-inside list-disc text-xs text-destructive">
                    {report.problems.map((problem, index) => (
                      <li key={index}>{problem}</li>
                    ))}
                  </ul>
                </div>
              )}
            </div>
          ) : null}

          {step === "confirm" ? (
            <div className="flex items-start gap-2 rounded-md border border-destructive/30 bg-destructive/5 p-3">
              <AlertTriangle className="mt-0.5 size-4 shrink-0 text-destructive" />
              <p className="text-sm text-destructive">
                Toutes les données actuelles (enfants, parents, employés, abonnements, paiements, présences, documents, etc.) seront remplacées par
                celles de cette sauvegarde. Les données actuelles sont conservées sur le disque par sécurité, mais ne seront plus utilisées par
                l'application après le redémarrage.
              </p>
            </div>
          ) : null}

          {step === "staged" ? (
            <p className="text-sm text-foreground">
              La restauration a été préparée avec succès. Aucune donnée actuelle n'a encore été modifiée — elles ne seront remplacées qu'après le
              redémarrage de l'application.
            </p>
          ) : null}

          {error ? <p className="text-sm text-destructive">{error}</p> : null}
        </div>

        <DialogFooter>
          {/*
            `picking` is deliberately left out of this button's own
            disabled condition — unlike `staging`/`restarting`, which
            are genuinely irreversible-in-progress actions, there is no
            way to meaningfully "cancel" an in-flight native file
            dialog from here. The user must always be able to close
            this dialog rather than be trapped waiting on it (Restore
            Intermittent Failure investigation, 2026-10-12); the
            request-id guard above ensures a late-resolving pick/verify
            from a closed dialog can never corrupt a fresh one.
          */}
          <Button variant="outline" onClick={() => handleOpenChange(false)} disabled={staging || restarting}>
            {step === "staged" ? "Plus tard" : "Annuler"}
          </Button>

          {step === "pick" ? (
            <Button onClick={() => void handlePickAndVerify()} disabled={picking}>
              {picking ? <Loader2 className="size-3.5 animate-spin" /> : <FileSearch className="size-3.5" />}
              Choisir et vérifier
            </Button>
          ) : null}

          {step === "reviewing" ? (
            <Button onClick={() => setStep("confirm")} disabled={!report?.ok}>
              Continuer
            </Button>
          ) : null}

          {step === "confirm" ? (
            <Button variant="destructive" onClick={() => void handleStage()} disabled={staging}>
              {staging ? <Loader2 className="size-3.5 animate-spin" /> : <RotateCcw className="size-3.5" />}
              Préparer la restauration
            </Button>
          ) : null}

          {step === "staged" ? (
            <Button variant="destructive" onClick={() => void handleRestartNow()} disabled={restarting}>
              {restarting ? <Loader2 className="size-3.5 animate-spin" /> : <RotateCcw className="size-3.5" />}
              Redémarrer maintenant
            </Button>
          ) : null}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
