import { useState } from "react";
import { History } from "lucide-react";

import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

import { AttendanceStatusBadge } from "./attendance-status-badge";
import { ChildAttendanceHistoryDialog } from "./child-attendance-history-dialog";
import { useRowPhotoPreviews } from "../hooks/use-row-photo-previews";
import { METHOD_LABELS, formatDateFr, formatTimeFr } from "../lib/attendance-format";
import type { ChildAttendanceRow } from "../types/attendance";

const HEADER_LABELS = ["Photo", "Enfant", "Classe", "Date", "Statut", "Méthode", "Heure", "Actions"];

/** Ledger table for the Attendance History page — every existing attendance record matching the page's own filters/pagination. Mirrors `FinancialTransactionsTable`'s exact shape. */
export function AttendanceTable({ data }: { data: ChildAttendanceRow[] }) {
  const [historyChild, setHistoryChild] = useState<{ id: number; name: string } | null>(null);
  const { photoUrlsByChildId } = useRowPhotoPreviews(data.map((row) => row.child_id));

  return (
    <>
      <div className="overflow-auto rounded-md border border-border">
        <Table>
          <TableHeader>
            <TableRow>
              {HEADER_LABELS.map((label) => (
                <TableHead key={label}>{label}</TableHead>
              ))}
            </TableRow>
          </TableHeader>
          <TableBody>
            {data.map((row) => {
              const photoUrl = photoUrlsByChildId.get(row.child_id) ?? null;
              const childName = `${row.child_first_name} ${row.child_last_name}`;

              return (
                <TableRow key={row.id}>
                  <TableCell>
                    <Avatar>
                      {photoUrl ? <AvatarImage src={photoUrl} alt="" /> : null}
                      <AvatarFallback>
                        {row.child_first_name.charAt(0)}
                        {row.child_last_name.charAt(0)}
                      </AvatarFallback>
                    </Avatar>
                  </TableCell>
                  <TableCell className="font-medium text-foreground">{childName}</TableCell>
                  <TableCell>{row.class_name ?? "—"}</TableCell>
                  <TableCell>{formatDateFr(row.date)}</TableCell>
                  <TableCell>
                    <AttendanceStatusBadge status={row.status} />
                  </TableCell>
                  <TableCell>{METHOD_LABELS[row.method]}</TableCell>
                  <TableCell>{formatTimeFr(row.check_in_time)}</TableCell>
                  <TableCell>
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={() => setHistoryChild({ id: row.child_id, name: childName })}
                      aria-label={`Voir l'historique de ${childName}`}
                    >
                      <History className="size-3.5" />
                      Historique
                    </Button>
                  </TableCell>
                </TableRow>
              );
            })}
          </TableBody>
        </Table>
      </div>

      <ChildAttendanceHistoryDialog
        childId={historyChild?.id ?? null}
        childName={historyChild?.name ?? ""}
        open={historyChild !== null}
        onOpenChange={(open) => {
          if (!open) setHistoryChild(null);
        }}
      />
    </>
  );
}

export function AttendanceTableSkeleton({ rows = 8 }: { rows?: number }) {
  return (
    <Table>
      <TableHeader>
        <TableRow>
          {HEADER_LABELS.map((label) => (
            <TableHead key={label}>{label}</TableHead>
          ))}
        </TableRow>
      </TableHeader>
      <TableBody>
        {Array.from({ length: rows }, (_, rowIndex) => (
          <TableRow key={rowIndex}>
            {HEADER_LABELS.map((label) => (
              <TableCell key={label}>
                <Skeleton className="h-4 w-full max-w-24" />
              </TableCell>
            ))}
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
