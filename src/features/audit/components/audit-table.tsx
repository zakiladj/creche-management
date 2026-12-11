import { Badge } from "@/components/ui/badge";
import { Skeleton } from "@/components/ui/skeleton";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

import { AUDIT_ACTION_LABELS, AUDIT_MODULE_LABELS, formatAuditDateTimeFr } from "../lib/audit-format";
import type { AuditLog } from "../types/audit";

const DESTRUCTIVE_ACTIONS = new Set(["DELETE", "USER_DEACTIVATED", "DEACTIVATE", "PASSWORD_RESET", "PERMISSIONS_UPDATED"]);

interface AuditTableProps {
  entries: AuditLog[];
}

/** Columns: Date / Utilisateur / Action / Module / Élément / Détails — exactly the spec's own example layout. Read-only: no row action of any kind (append-only, Admin-view-only). */
export function AuditTable({ entries }: AuditTableProps) {
  return (
    <div className="overflow-auto rounded-md border border-border">
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead>Date</TableHead>
            <TableHead>Utilisateur</TableHead>
            <TableHead>Action</TableHead>
            <TableHead>Module</TableHead>
            <TableHead>Élément</TableHead>
            <TableHead>Détails</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {entries.map((entry) => (
            <TableRow key={entry.id}>
              <TableCell className="whitespace-nowrap text-muted-foreground">{formatAuditDateTimeFr(entry.created_at)}</TableCell>
              <TableCell className="font-medium text-foreground">{entry.full_name_snapshot}</TableCell>
              <TableCell>
                <Badge variant={DESTRUCTIVE_ACTIONS.has(entry.action) ? "destructive" : "secondary"}>{AUDIT_ACTION_LABELS[entry.action]}</Badge>
              </TableCell>
              <TableCell>{AUDIT_MODULE_LABELS[entry.module]}</TableCell>
              <TableCell>{entry.entity_label ?? "—"}</TableCell>
              <TableCell className="max-w-64 truncate text-muted-foreground" title={entry.details ?? undefined}>
                {entry.details ?? "—"}
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
}

export function AuditTableSkeleton({ rows = 8 }: { rows?: number }) {
  return (
    <div className="flex flex-col gap-2">
      {Array.from({ length: rows }).map((_, index) => (
        <Skeleton key={index} className="h-9 w-full" />
      ))}
    </div>
  );
}
