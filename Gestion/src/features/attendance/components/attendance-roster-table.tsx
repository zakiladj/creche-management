import { useState } from "react";
import { History, Pencil } from "lucide-react";

import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Badge } from "@/components/ui/badge";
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

import type { Child } from "@/features/children/types/child";
import { usePermission } from "@/features/auth/hooks/use-permission";

import { AttendanceStatusBadge } from "./attendance-status-badge";
import { ChildAttendanceHistoryDialog } from "./child-attendance-history-dialog";
import { MarkAttendanceDialog } from "./mark-attendance-dialog";
import { useRowPhotoPreviews } from "../hooks/use-row-photo-previews";
import type { ChildAttendanceRow } from "../types/attendance";

const HEADER_LABELS = ["Photo", "Enfant", "N° inscription", "Statut", "Notes", "Actions"];

interface AttendanceRosterTableProps {
  roster: Child[];
  attendanceByChildId: Map<number, ChildAttendanceRow>;
  classId: number | null;
  date: string;
  onSaved: () => void;
}

/** One row per active roster child for the selected class/date — the Manual Attendance page's own table, merging `roster` (this class's active children) with `attendanceByChildId` (that day's already-recorded rows) client-side (bounded, non-paginated roster — same precedent `ClassDetailPage` already set). */
export function AttendanceRosterTable({ roster, attendanceByChildId, classId, date, onSaved }: AttendanceRosterTableProps) {
  const { manage } = usePermission("ATTENDANCE");
  const [markingChild, setMarkingChild] = useState<Child | null>(null);
  const [historyChild, setHistoryChild] = useState<{ id: number; name: string } | null>(null);
  const { photoUrlsByChildId } = useRowPhotoPreviews(roster.map((child) => child.id));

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
            {roster.map((child) => {
              const photoUrl = photoUrlsByChildId.get(child.id) ?? null;
              const childName = `${child.first_name} ${child.last_name}`;
              const record = attendanceByChildId.get(child.id) ?? null;

              return (
                <TableRow key={child.id}>
                  <TableCell>
                    <Avatar>
                      {photoUrl ? <AvatarImage src={photoUrl} alt="" /> : null}
                      <AvatarFallback>
                        {child.first_name.charAt(0)}
                        {child.last_name.charAt(0)}
                      </AvatarFallback>
                    </Avatar>
                  </TableCell>
                  <TableCell className="font-medium text-foreground">{childName}</TableCell>
                  <TableCell>{child.registration_number}</TableCell>
                  <TableCell>
                    {record ? <AttendanceStatusBadge status={record.status} /> : <Badge variant="secondary">Non marqué</Badge>}
                  </TableCell>
                  <TableCell className="max-w-48 truncate text-muted-foreground" title={record?.notes ?? undefined}>
                    {record?.notes ?? "—"}
                  </TableCell>
                  <TableCell>
                    <div className="flex flex-wrap items-center gap-1.5 whitespace-nowrap">
                      {manage && (
                        <Button
                          variant={record ? "outline" : "default"}
                          size="sm"
                          onClick={() => setMarkingChild(child)}
                          aria-label={record ? `Modifier la présence de ${childName}` : `Marquer la présence de ${childName}`}
                        >
                          {record ? <Pencil className="size-3.5" /> : null}
                          {record ? "Modifier" : "Marquer"}
                        </Button>
                      )}
                      <Button
                        variant="outline"
                        size="sm"
                        onClick={() => setHistoryChild({ id: child.id, name: childName })}
                        aria-label={`Voir l'historique de ${childName}`}
                      >
                        <History className="size-3.5" />
                        Historique
                      </Button>
                    </div>
                  </TableCell>
                </TableRow>
              );
            })}
          </TableBody>
        </Table>
      </div>

      {markingChild ? (
        <MarkAttendanceDialog
          open={markingChild !== null}
          onOpenChange={(open) => {
            if (!open) setMarkingChild(null);
          }}
          childId={markingChild.id}
          childName={`${markingChild.first_name} ${markingChild.last_name}`}
          classId={classId}
          date={date}
          existingRecord={attendanceByChildId.get(markingChild.id) ?? null}
          onSaved={() => {
            setMarkingChild(null);
            onSaved();
          }}
        />
      ) : null}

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

export function AttendanceRosterTableSkeleton({ rows = 6 }: { rows?: number }) {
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
