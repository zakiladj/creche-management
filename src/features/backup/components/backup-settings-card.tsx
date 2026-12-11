import { useEffect, useState } from "react";
import { Database, FolderOpen, HardDrive, Loader2, RefreshCw } from "lucide-react";
import { toast } from "sonner";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";

import { selectBackupDestinationFolder } from "../api/backup-api";
import { useBackupStatus } from "../hooks/use-backup-status";
import { useCreateBackup } from "../hooks/use-create-backup";
import { useUpdateBackupSettings } from "../hooks/use-update-backup-settings";
import {
  BACKUP_LOCAL_STATUS_LABELS,
  BACKUP_RUN_KIND_LABELS,
  BACKUP_USB_STATUS_LABELS,
  formatBackupTimestampFr,
  formatBytesFr,
  isOverdue,
} from "../lib/backup-format";
import type { BackupApiError, BackupLocalStatus, BackupUsbStatus } from "../types/backup";
import { RestoreBackupDialog } from "./restore-backup-dialog";

function DetailField({ label, value }: { label: string; value: React.ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-xs font-medium text-muted-foreground">{label}</span>
      <span className="text-sm text-foreground">{value}</span>
    </div>
  );
}

function localStatusVariant(status: BackupLocalStatus): "success" | "destructive" | "secondary" {
  if (status === "SUCCESS") return "success";
  if (status === "FAILED" || status === "INTERRUPTED") return "destructive";
  return "secondary";
}

function usbStatusVariant(status: BackupUsbStatus): "success" | "destructive" | "secondary" {
  if (status === "SUCCESS") return "success";
  if (status === "FAILED") return "destructive";
  return "secondary";
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<BackupApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * "Sauvegarde et restauration" section of the Settings page (Phase
 * 17) — a new card added to the *existing* `CrecheSettingsPage`,
 * never a new route/nav item (this phase's own explicit "within the
 * existing Settings area" instruction). Configuration changes
 * (enable/disable auto-backup, pick a destination) save immediately
 * on their own action — there is no separate "Modifier"/"Enregistrer"
 * mode switch here, unlike `CrecheSettingsForm`, since each control
 * here is already a single, self-contained action (a checkbox, a
 * folder picker) rather than a multi-field form.
 */
export function BackupSettingsCard() {
  const { status, error, reload } = useBackupStatus();
  const { updateBackupSettings, loading: savingSettings } = useUpdateBackupSettings();
  const { createBackup, loading: creatingBackup } = useCreateBackup();
  const [restoreDialogOpen, setRestoreDialogOpen] = useState(false);
  const [pickingDestination, setPickingDestination] = useState<"local" | "usb" | null>(null);

  // Phase 17: a scheduled backup can complete in the background while
  // this page is open (the weekly scheduler runs on its own thread,
  // independent of any open window) — refreshing once when the tab
  // regains focus is enough to pick that up, the same "no polling,
  // refresh on a real trigger" convention every other page in this
  // project already follows (rule 123's own reasoning, applied here).
  useEffect(() => {
    function handleFocus() {
      reload();
    }
    window.addEventListener("focus", handleFocus);
    return () => window.removeEventListener("focus", handleFocus);
  }, [reload]);

  async function handleToggleAutoBackup(enabled: boolean) {
    if (!status) return;
    try {
      await updateBackupSettings({
        auto_backup_enabled: enabled,
        local_destination_path: status.settings.local_destination_path,
        usb_destination_path: status.settings.usb_destination_path,
      });
      reload();
    } catch (err) {
      console.error("[backup] update_backup_settings_command failed:", err);
      toast.error(toErrorMessage(err));
    }
  }

  async function handlePickDestination(kind: "local" | "usb") {
    if (!status || pickingDestination) return;
    setPickingDestination(kind);
    try {
      const picked = await selectBackupDestinationFolder();
      if (picked === null) return;
      await updateBackupSettings({
        auto_backup_enabled: status.settings.auto_backup_enabled,
        local_destination_path: kind === "local" ? picked : status.settings.local_destination_path,
        usb_destination_path: kind === "usb" ? picked : status.settings.usb_destination_path,
      });
      reload();
    } catch (err) {
      console.error("[backup] update_backup_settings_command failed:", err);
      toast.error(toErrorMessage(err));
    } finally {
      setPickingDestination(null);
    }
  }

  async function handleCreateBackupNow() {
    try {
      const run = await createBackup();
      if (run.local_status === "SUCCESS") {
        toast.success(run.usb_status === "SUCCESS" ? "Sauvegarde locale et USB créées avec succès." : "Sauvegarde locale créée avec succès.");
      } else {
        toast.error("La sauvegarde a échoué.");
      }
      reload();
    } catch (err) {
      console.error("[backup] create_backup_command failed:", err);
      toast.error(toErrorMessage(err));
    }
  }

  // Deliberately `!status` alone, never `loading || !status`: `loading`
  // is also `true` for every *background* `reload()` (e.g. the window
  // -focus listener below, which fires on every native dialog close —
  // including the Restore dialog's own file picker). Gating on
  // `loading` too would unmount this entire branch, and with it
  // `<RestoreBackupDialog>`, every single time a background reload
  // happens to overlap with it — discarding that dialog's in-flight
  // pick/verify state and silently resetting it to "pick" with no
  // error shown the moment the reload resolves and remounts a fresh
  // instance. This was the actual root cause of "Choisir et vérifier
  // closes the picker but nothing happens" (Restore Lifecycle Bug
  // investigation, 2026-10-12) — the two earlier fixes (connection
  // -lock scoping, the `picking`/stale-request guard) were real
  // improvements but could not have fixed this, since they assume the
  // dialog component instance survives, and it did not. Once `status`
  // has been fetched the first time, every later reload — successful
  // or failed — must update in place, never blank the already-rendered
  // card or any of its children.
  if (!status) {
    return (
      <Card>
        <CardHeader>
          <CardTitle>Sauvegarde et restauration</CardTitle>
        </CardHeader>
        <CardContent className="flex flex-col gap-3">
          {error ? <p className="text-sm text-destructive">{error}</p> : <Skeleton className="h-32 w-full" />}
        </CardContent>
      </Card>
    );
  }

  const { settings, latest_run: latestRun, next_due_at: nextDueAt } = status;
  const overdue = settings.auto_backup_enabled && nextDueAt !== null && isOverdue(nextDueAt);

  return (
    <>
      <Card>
        <CardHeader>
          <CardTitle>Sauvegarde et restauration</CardTitle>
        </CardHeader>
        <CardContent className="flex flex-col gap-5">
          <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <DetailField
              label="Sauvegarde automatique"
              value={
                <label className="flex items-center gap-2">
                  <input
                    type="checkbox"
                    aria-label="Activer la sauvegarde automatique"
                    checked={settings.auto_backup_enabled}
                    disabled={savingSettings}
                    onChange={(event) => void handleToggleAutoBackup(event.target.checked)}
                    className="size-4 accent-primary"
                  />
                  <span>{settings.auto_backup_enabled ? "Activée" : "Désactivée"}</span>
                </label>
              }
            />
            <DetailField label="Fréquence" value="Hebdomadaire" />

            <DetailField
              label="Emplacement local"
              value={
                <div className="flex flex-wrap items-center gap-2">
                  <span className="truncate" title={settings.local_destination_path ?? undefined}>
                    {settings.local_destination_path ?? "Non configuré"}
                  </span>
                  <Button variant="outline" size="sm" disabled={pickingDestination !== null} onClick={() => void handlePickDestination("local")}>
                    {pickingDestination === "local" ? <Loader2 className="size-3.5 animate-spin" /> : <FolderOpen className="size-3.5" />}
                    Choisir...
                  </Button>
                </div>
              }
            />
            <DetailField
              label="Emplacement externe (USB)"
              value={
                <div className="flex flex-wrap items-center gap-2">
                  <span className="truncate" title={settings.usb_destination_path ?? undefined}>
                    {settings.usb_destination_path ?? "Non configuré"}
                  </span>
                  <Button variant="outline" size="sm" disabled={pickingDestination !== null} onClick={() => void handlePickDestination("usb")}>
                    {pickingDestination === "usb" ? <Loader2 className="size-3.5 animate-spin" /> : <FolderOpen className="size-3.5" />}
                    Choisir...
                  </Button>
                </div>
              }
            />

            <DetailField
              label="Dernière sauvegarde locale réussie"
              value={settings.last_local_backup_at ? formatBackupTimestampFr(settings.last_local_backup_at) : "Jamais"}
            />
            <DetailField
              label="Dernière copie USB réussie"
              value={
                settings.usb_destination_path === null
                  ? "—"
                  : settings.last_usb_backup_at
                    ? formatBackupTimestampFr(settings.last_usb_backup_at)
                    : settings.usb_pending
                      ? "En attente"
                      : "Jamais"
              }
            />

            <DetailField
              label="Prochaine sauvegarde"
              value={
                !settings.auto_backup_enabled || nextDueAt === null ? (
                  "Désactivée"
                ) : (
                  <span className={overdue ? "text-warning" : undefined}>
                    {formatBackupTimestampFr(nextDueAt)}
                    {overdue ? " (en retard)" : ""}
                  </span>
                )
              }
            />
            <DetailField
              label="Espace disponible"
              value={
                <span className="flex flex-col gap-0.5">
                  <span>Local : {status.local_destination_available_bytes !== null ? formatBytesFr(status.local_destination_available_bytes) : "—"}</span>
                  <span>USB : {status.usb_destination_available_bytes !== null ? formatBytesFr(status.usb_destination_available_bytes) : "—"}</span>
                </span>
              }
            />

            <DetailField
              label="État de la dernière sauvegarde"
              value={
                latestRun ? (
                  <span className="flex flex-wrap items-center gap-2">
                    <span className="text-xs text-muted-foreground">{BACKUP_RUN_KIND_LABELS[latestRun.kind]} —</span>
                    <Badge variant={localStatusVariant(latestRun.local_status)}>Local : {BACKUP_LOCAL_STATUS_LABELS[latestRun.local_status]}</Badge>
                    {latestRun.usb_status !== "NOT_APPLICABLE" ? (
                      <Badge variant={usbStatusVariant(latestRun.usb_status)}>USB : {BACKUP_USB_STATUS_LABELS[latestRun.usb_status]}</Badge>
                    ) : null}
                  </span>
                ) : (
                  "Aucune sauvegarde pour le moment"
                )
              }
            />
          </div>

          {latestRun?.local_error ? <p className="text-xs text-destructive">{latestRun.local_error}</p> : null}
          {latestRun?.usb_error ? <p className="text-xs text-warning">{latestRun.usb_error}</p> : null}

          <div className="flex flex-wrap gap-2 border-t border-border pt-4">
            <Button size="sm" disabled={creatingBackup} onClick={() => void handleCreateBackupNow()}>
              {creatingBackup ? <Loader2 className="size-3.5 animate-spin" /> : <Database className="size-3.5" />}
              Créer une sauvegarde maintenant
            </Button>
            <Button variant="outline" size="sm" onClick={() => setRestoreDialogOpen(true)}>
              <HardDrive className="size-3.5" />
              Restaurer une sauvegarde
            </Button>
            <Button variant="outline" size="sm" onClick={reload} aria-label="Actualiser">
              <RefreshCw className="size-3.5" />
            </Button>
          </div>

          {status.history.length > 0 ? (
            <div className="flex flex-col gap-2 border-t border-border pt-4">
              <h4 className="text-sm font-medium text-foreground">Historique des sauvegardes</h4>
              <ul className="flex flex-col gap-1.5">
                {status.history.slice(0, 10).map((run) => (
                  <li key={run.id} className="flex flex-wrap items-center gap-2 text-xs text-muted-foreground">
                    <span>{formatBackupTimestampFr(run.started_at)}</span>
                    <span>·</span>
                    <span>{BACKUP_RUN_KIND_LABELS[run.kind]}</span>
                    <Badge variant={localStatusVariant(run.local_status)}>{BACKUP_LOCAL_STATUS_LABELS[run.local_status]}</Badge>
                    {run.usb_status !== "NOT_APPLICABLE" ? (
                      <Badge variant={usbStatusVariant(run.usb_status)}>USB : {BACKUP_USB_STATUS_LABELS[run.usb_status]}</Badge>
                    ) : null}
                  </li>
                ))}
              </ul>
            </div>
          ) : null}
        </CardContent>
      </Card>

      <RestoreBackupDialog
        open={restoreDialogOpen}
        onOpenChange={setRestoreDialogOpen}
      />
    </>
  );
}
