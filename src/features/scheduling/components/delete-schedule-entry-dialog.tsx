import { Loader2, Trash2 } from "lucide-react";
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

import { useDeleteScheduleEntry } from "../hooks/use-delete-schedule-entry";
import { toScheduleErrorMessage } from "../lib/schedule-format";
import type { ScheduleEntryRow } from "../types/schedule";

interface DeleteScheduleEntryDialogProps {
  entry: ScheduleEntryRow;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Called after a successful delete, so the caller can re-fetch the week and close the dialog (rule 54). */
  onDeleted: () => void;
}

/**
 * Confirmation step in front of `useDeleteScheduleEntry`, mirroring
 * `DeleteSubscriptionPlanDialog`'s exact shape. A genuine hard delete
 * affecting only this one row — no cascade to the referenced class,
 * employee, or any child data (there is nothing for this table to
 * cascade to).
 */
export function DeleteScheduleEntryDialog({ entry, open, onOpenChange, onDeleted }: DeleteScheduleEntryDialogProps) {
  const { deleteEntry, loading } = useDeleteScheduleEntry();

  async function handleConfirm() {
    try {
      await deleteEntry(entry.id);
      onOpenChange(false);
      onDeleted();
    } catch (err) {
      console.error("[scheduling] delete_schedule_entry_command failed:", err);
      toast.error(toScheduleErrorMessage(err));
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Supprimer l'activité</DialogTitle>
          <DialogDescription>
            Voulez-vous vraiment supprimer « {entry.activity_name} » ({entry.start_time} – {entry.end_time}) ? Cette action est irréversible.
          </DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)} disabled={loading}>
            Annuler
          </Button>
          <Button variant="destructive" onClick={() => void handleConfirm()} disabled={loading}>
            {loading ? <Loader2 className="size-3.5 animate-spin" /> : <Trash2 className="size-3.5" />}
            Confirmer
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
