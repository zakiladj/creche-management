import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

import { AttendanceStatusBadge } from "@/features/attendance/components/attendance-status-badge";
import { formatTimeFr } from "@/features/attendance/lib/attendance-format";
import { DAY_TYPE_LABELS } from "@/features/subscriptions/lib/subscription-format";

import { useRowPhotoPreviews } from "../hooks/use-row-photo-previews";
import { NOT_RECORDED_FR } from "../lib/report-format";
import type { AttendanceReportRow } from "../types/report";

const HEADER_LABELS = ["Photo", "Nom", "Prénom", "N° inscription", "Classe", "Statut", "Heure d'entrée", "Heure de sortie", "Type de journée"];

/**
 * The one shared detail table reused by the Daily/Class/Child reports
 * — exactly the columns this phase's own spec named. Read-only: no
 * row action can mutate an attendance record (Reports never touch the
 * Manual Attendance/Barcode Scanner workflows). `day_type` shows
 * "Non renseigné" rather than a fabricated value whenever it could not
 * be historically resolved (see `AttendanceReportRow.day_type`'s own
 * doc comment).
 */
export function AttendanceReportTable({ data }: { data: AttendanceReportRow[] }) {
  const { photoUrlsByChildId } = useRowPhotoPreviews(data.map((row) => row.child_id));

  return (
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
                <TableCell className="font-medium text-foreground">{row.child_last_name}</TableCell>
                <TableCell>{row.child_first_name}</TableCell>
                <TableCell>{row.registration_number}</TableCell>
                <TableCell>{row.class_name ?? "—"}</TableCell>
                <TableCell>
                  <AttendanceStatusBadge status={row.status} />
                </TableCell>
                <TableCell>{formatTimeFr(row.check_in_time)}</TableCell>
                <TableCell>{formatTimeFr(row.check_out_time)}</TableCell>
                <TableCell>{row.day_type ? DAY_TYPE_LABELS[row.day_type] : NOT_RECORDED_FR}</TableCell>
              </TableRow>
            );
          })}
        </TableBody>
      </Table>
    </div>
  );
}

export function AttendanceReportTableSkeleton({ rows = 8 }: { rows?: number }) {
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
