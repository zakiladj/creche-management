import { useEffect, useState } from "react";
import { CalendarCheck, Loader2 } from "lucide-react";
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
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";

import { useCreateAttendance } from "../hooks/use-create-attendance";
import { useUpdateAttendance } from "../hooks/use-update-attendance";
import { STATUS_LABELS } from "../lib/attendance-format";
import type { AttendanceStatus, ChildAttendanceRow } from "../types/attendance";

const STATUSES: AttendanceStatus[] = ["PRESENT", "ABSENT", "LATE", "EXCUSED"];

interface MarkAttendanceDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  childId: number;
  childName: string;
  classId: number | null;
  date: string;
  /** The child's already-existing record for this day, if any — switches the dialog into "Modifier" mode instead of "Marquer". */
  existingRecord: ChildAttendanceRow | null;
  /** Called once the attendance has been recorded/updated, so the caller can refresh its own roster (rule 54). */
  onSaved: (row: ChildAttendanceRow) => void;
}

/** Status + optional notes dialog for one child's attendance on one day — used by the Manual Attendance page's roster for both a fresh entry (`create_attendance`) and a correction to an already-marked day (`update_attendance`). */
export function MarkAttendanceDialog({
  open,
  onOpenChange,
  childId,
  childName,
  classId,
  date,
  existingRecord,
  onSaved,
}: MarkAttendanceDialogProps) {
  const [status, setStatus] = useState<AttendanceStatus>(existingRecord?.status ?? "PRESENT");
  const [notes, setNotes] = useState(existingRecord?.notes ?? "");

  const { createAttendance, loading: creating } = useCreateAttendance();
  const { updateAttendance, loading: updating } = useUpdateAttendance();
  const loading = creating || updating;
  const isEditing = existingRecord !== null;

  useEffect(() => {
    if (open) {
      setStatus(existingRecord?.status ?? "PRESENT");
      setNotes(existingRecord?.notes ?? "");
    }
  }, [open, existingRecord]);

  async function handleSave() {
    try {
      const row = isEditing
        ? await updateAttendance(existingRecord!.id, { status, notes: notes.trim() || undefined })
        : await createAttendance({ child_id: childId, class_id: classId ?? undefined, date, status, notes: notes.trim() || undefined });
      toast.success(isEditing ? "Présence modifiée avec succès." : "Présence enregistrée avec succès.");
      onOpenChange(false);
      onSaved(row);
    } catch (err) {
      console.error("[attendance] mark attendance failed:", err);
      toast.error(isEditing ? "Impossible de modifier cette présence." : "Impossible d'enregistrer cette présence.");
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{isEditing ? "Modifier la présence" : "Marquer la présence"} — {childName}</DialogTitle>
          <DialogDescription>
            {isEditing ? "Ajustez le statut ou les notes pour cette journée." : "Choisissez le statut de présence pour cette journée."}
          </DialogDescription>
        </DialogHeader>

        <div className="flex flex-col gap-4">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="mark-attendance-status">Statut</Label>
            <Select value={status} onValueChange={(value) => setStatus(value as AttendanceStatus)}>
              <SelectTrigger id="mark-attendance-status" className="w-full">
                <SelectValue>{(value: AttendanceStatus) => STATUS_LABELS[value]}</SelectValue>
              </SelectTrigger>
              <SelectContent>
                {STATUSES.map((option) => (
                  <SelectItem key={option} value={option}>
                    {STATUS_LABELS[option]}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="mark-attendance-notes">Notes (optionnel)</Label>
            <Textarea
              id="mark-attendance-notes"
              value={notes}
              onChange={(event) => setNotes(event.target.value)}
              placeholder="Ex. Retard bus, absence justifiée par un certificat médical…"
            />
          </div>
        </div>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)} disabled={loading}>
            Annuler
          </Button>
          <Button onClick={() => void handleSave()} disabled={loading}>
            {loading ? <Loader2 className="size-3.5 animate-spin" /> : <CalendarCheck className="size-3.5" />}
            Enregistrer
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
