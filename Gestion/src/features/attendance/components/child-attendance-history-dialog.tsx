import { CalendarCheck, Loader2 } from "lucide-react";

import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

import { AttendanceStatusBadge } from "./attendance-status-badge";
import { useChildAttendanceHistory } from "../hooks/use-child-attendance-history";
import { METHOD_LABELS, formatDateFr, formatTimeFr } from "../lib/attendance-format";

interface ChildAttendanceHistoryDialogProps {
  childId: number | null;
  childName: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

/** Full attendance history for one child — reads `get_child_attendance_history`, the one command with no other frontend consumer this phase (unpaginated, mirrors `PaymentHistoryCard`'s own reasoning for a single subscription's payments). Opened from a "Historique" row action on both the Manual Attendance roster and the Attendance History ledger. */
export function ChildAttendanceHistoryDialog({ childId, childName, open, onOpenChange }: ChildAttendanceHistoryDialogProps) {
  const { history, loading, error, reload } = useChildAttendanceHistory(open ? childId : null);

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-xl">
        <DialogHeader>
          <DialogTitle>Historique des présences — {childName}</DialogTitle>
          <DialogDescription>Chaque jour où une présence a été enregistrée pour cet enfant.</DialogDescription>
        </DialogHeader>

        {error ? (
          <ErrorState title="Impossible de charger l'historique." description={error} onRetry={reload} />
        ) : loading ? (
          <div className="flex items-center justify-center py-8 text-muted-foreground">
            <Loader2 className="size-5 animate-spin" />
          </div>
        ) : history.length === 0 ? (
          <EmptyState icon={CalendarCheck} title="Aucune présence enregistrée" description="Cet enfant n'a pas encore de présence enregistrée." />
        ) : (
          <div className="max-h-96 overflow-auto rounded-md border border-border">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Date</TableHead>
                  <TableHead>Statut</TableHead>
                  <TableHead>Méthode</TableHead>
                  <TableHead>Heure</TableHead>
                  <TableHead>Notes</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {history.map((record) => (
                  <TableRow key={record.id}>
                    <TableCell>{formatDateFr(record.date)}</TableCell>
                    <TableCell>
                      <AttendanceStatusBadge status={record.status} />
                    </TableCell>
                    <TableCell>{METHOD_LABELS[record.method]}</TableCell>
                    <TableCell>{formatTimeFr(record.check_in_time)}</TableCell>
                    <TableCell className="max-w-48 truncate text-muted-foreground" title={record.notes ?? undefined}>
                      {record.notes ?? "—"}
                    </TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </div>
        )}
      </DialogContent>
    </Dialog>
  );
}
