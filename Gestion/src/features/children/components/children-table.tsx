import { ArrowDown, ArrowUp, ArrowUpDown, Eye, Pencil } from "lucide-react";
import { Link } from "react-router";
import { flexRender } from "@tanstack/react-table";
import { getCoreRowModel, useLegacyTable, type LegacyColumnDef } from "@tanstack/react-table/legacy";

import { cn } from "@/lib/utils";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { Skeleton } from "@/components/ui/skeleton";
import { Button } from "@/components/ui/button";
import { usePermission } from "@/features/auth/hooks/use-permission";
import { ChildStatusBadge } from "./child-status-badge";
import type { Child, ChildSortField, ChildStatus, SortDirection } from "../types/child";
import { formatAgeFr, formatDateFr } from "../lib/child-format";

/**
 * The two primary row actions (View/Edit) are always-visible buttons, not
 * hidden behind a dropdown menu — there are only two of them, and both are
 * common enough to warrant one click instead of two. "Modifier" (a MANAGE
 * action) is hidden entirely for a user without `CHILDREN` `can_manage`
 * (Phase 16.1) — a read-only Assistant may still open "Voir". This is a
 * display decision only: `update_child`'s own backend command re-checks
 * the exact same permission independently regardless of what renders here.
 */
function ChildRowActions({ child }: { child: Child }) {
  const { manage } = usePermission("CHILDREN");
  const fullName = `${child.first_name} ${child.last_name}`;

  return (
    <div className="flex items-center gap-1.5 whitespace-nowrap">
      <Button
        variant="outline"
        size="sm"
        render={<Link to={`/children/${child.id}`} />}
        aria-label={`Voir la fiche de ${fullName}`}
      >
        <Eye />
        Voir
      </Button>
      {manage && (
        <Button
          variant="default"
          size="sm"
          render={<Link to={`/children/${child.id}/edit`} />}
          aria-label={`Modifier ${fullName}`}
        >
          <Pencil />
          Modifier
        </Button>
      )}
    </div>
  );
}

/** Column definitions never depend on props/state, so this is created once. */
const columns: LegacyColumnDef<Child>[] = [
  {
    accessorKey: "registration_number",
    header: "N° inscription",
    cell: (info) => (
      <span className="font-medium text-foreground">{info.getValue<string>()}</span>
    ),
  },
  {
    id: "full_name",
    accessorFn: (row) => `${row.first_name} ${row.last_name}`,
    header: "Nom complet",
  },
  {
    accessorKey: "date_of_birth",
    header: "Date de naissance",
    cell: (info) => formatDateFr(info.getValue<string>()),
  },
  {
    id: "age",
    accessorFn: (row) => row.date_of_birth,
    header: "Âge",
    cell: (info) => formatAgeFr(info.getValue<string>()),
  },
  {
    accessorKey: "group_name",
    header: "Groupe",
    cell: (info) => info.getValue<string | null>() ?? "—",
  },
  {
    accessorKey: "enrollment_date",
    header: "Date d'inscription",
    cell: (info) => formatDateFr(info.getValue<string>()),
  },
  {
    accessorKey: "primary_phone",
    header: "Téléphone principal",
    cell: (info) => {
      const phone = info.getValue<string | null>();

      return phone ? (
        <span className="whitespace-nowrap">{phone}</span>
      ) : (
        <span className="text-muted-foreground">—</span>
      );
    },
  },
  {
    accessorKey: "status",
    header: "Statut",
    cell: (info) => <ChildStatusBadge status={info.getValue<ChildStatus>()} />,
  },
  {
    id: "actions",
    header: "Actions",
    cell: (info) => <ChildRowActions child={info.row.original} />,
  },
];

/**
 * Static header labels rendered ourselves (not via TanStack's header render
 * path), since sorting is entirely server-side: a header is just a label,
 * optionally a button that reports a sort request up to the parent.
 */
const HEADER_CONFIG: { id: string; label: string; sortField?: ChildSortField }[] = [
  { id: "registration_number", label: "N° inscription", sortField: "registration_number" },
  { id: "full_name", label: "Nom complet", sortField: "last_name" },
  { id: "date_of_birth", label: "Date de naissance", sortField: "date_of_birth" },
  { id: "age", label: "Âge" },
  { id: "group_name", label: "Groupe" },
  { id: "enrollment_date", label: "Date d'inscription", sortField: "enrollment_date" },
  { id: "primary_phone", label: "Téléphone principal" },
  { id: "status", label: "Statut" },
  { id: "actions", label: "Actions" },
];

interface SortableHeaderProps {
  label: string;
  field: ChildSortField;
  sortBy: ChildSortField;
  sortDirection: SortDirection;
  onSortChange: (field: ChildSortField, direction: SortDirection) => void;
}

function SortableHeader({
  label,
  field,
  sortBy,
  sortDirection,
  onSortChange,
}: SortableHeaderProps) {
  const isActive = sortBy === field;
  const Icon = isActive ? (sortDirection === "asc" ? ArrowUp : ArrowDown) : ArrowUpDown;

  return (
    <button
      type="button"
      onClick={() => onSortChange(field, isActive && sortDirection === "asc" ? "desc" : "asc")}
      className="inline-flex items-center gap-1 text-left hover:text-foreground"
    >
      {label}
      <Icon className={cn("size-3.5", isActive ? "text-foreground" : "text-muted-foreground/50")} />
    </button>
  );
}

interface ChildrenTableProps {
  data: Child[];
  sortBy: ChildSortField;
  sortDirection: SortDirection;
  onSortChange: (field: ChildSortField, direction: SortDirection) => void;
}

export function ChildrenTable({ data, sortBy, sortDirection, onSortChange }: ChildrenTableProps) {
  const table = useLegacyTable({
    data,
    columns,
    getCoreRowModel: getCoreRowModel(),
  });

  return (
    <Table>
      <TableHeader>
        <TableRow>
          {HEADER_CONFIG.map((column) => (
            <TableHead key={column.id}>
              {column.sortField ? (
                <SortableHeader
                  label={column.label}
                  field={column.sortField}
                  sortBy={sortBy}
                  sortDirection={sortDirection}
                  onSortChange={onSortChange}
                />
              ) : (
                column.label
              )}
            </TableHead>
          ))}
        </TableRow>
      </TableHeader>
      <TableBody>
        {table.getRowModel().rows.map((row) => (
          <TableRow key={row.id}>
            {row.getVisibleCells().map((cell) => (
              <TableCell key={cell.id}>
                {flexRender(cell.column.columnDef.cell, cell.getContext())}
              </TableCell>
            ))}
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}

export function ChildrenTableSkeleton({ rows = 8 }: { rows?: number }) {
  return (
    <Table>
      <TableHeader>
        <TableRow>
          {HEADER_CONFIG.map((column) => (
            <TableHead key={column.id}>{column.label}</TableHead>
          ))}
        </TableRow>
      </TableHeader>
      <TableBody>
        {Array.from({ length: rows }, (_, rowIndex) => (
          <TableRow key={rowIndex}>
            {HEADER_CONFIG.map((column) => (
              <TableCell key={column.id}>
                <Skeleton className="h-4 w-full max-w-32" />
              </TableCell>
            ))}
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
