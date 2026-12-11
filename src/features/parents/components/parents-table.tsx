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
import type { Parent, ParentSortField, SortDirection } from "../types/parent";

/**
 * "Voir" is a real link to `/parents/:id` (Step 9.6.5). "Modifier" is now
 * also a real link, to `/parents/:id/edit` (Step 9.8) — matching
 * `ChildRowActions`'s exact `Eye`/`Pencil` pattern (rule 61); the
 * disabled-button-plus-tooltip placeholder this used before Step 9.8 is
 * gone. "Modifier" is hidden without `PARENTS` `can_manage` (Phase 16.1),
 * same as `ChildRowActions`.
 */
function ParentRowActions({ parent }: { parent: Parent }) {
  const { manage } = usePermission("PARENTS");
  const fullName = `${parent.first_name} ${parent.last_name}`;

  return (
    <div className="flex items-center gap-1.5 whitespace-nowrap">
      <Button
        variant="outline"
        size="sm"
        render={<Link to={`/parents/${parent.id}`} />}
        aria-label={`Voir la fiche de ${fullName}`}
      >
        <Eye />
        Voir
      </Button>
      {manage && (
        <Button
          variant="default"
          size="sm"
          render={<Link to={`/parents/${parent.id}/edit`} />}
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
const columns: LegacyColumnDef<Parent>[] = [
  {
    accessorKey: "first_name",
    header: "Prénom",
    cell: (info) => (
      <span className="font-medium text-foreground">{info.getValue<string>()}</span>
    ),
  },
  {
    accessorKey: "last_name",
    header: "Nom",
  },
  {
    accessorKey: "phone",
    header: "Téléphone",
    cell: (info) => <span className="whitespace-nowrap">{info.getValue<string>()}</span>,
  },
  {
    accessorKey: "email",
    header: "Email",
    cell: (info) => info.getValue<string | null>() ?? <span className="text-muted-foreground">—</span>,
  },
  {
    accessorKey: "profession",
    header: "Profession",
    cell: (info) => info.getValue<string | null>() ?? <span className="text-muted-foreground">—</span>,
  },
  {
    id: "actions",
    header: "Actions",
    cell: (info) => <ParentRowActions parent={info.row.original} />,
  },
];

/**
 * Static header labels rendered ourselves (not via TanStack's header render
 * path), since sorting is entirely server-side — same convention as
 * `ChildrenTable`.
 */
const HEADER_CONFIG: { id: string; label: string; sortField?: ParentSortField }[] = [
  { id: "first_name", label: "Prénom", sortField: "first_name" },
  { id: "last_name", label: "Nom", sortField: "last_name" },
  { id: "phone", label: "Téléphone", sortField: "phone" },
  { id: "email", label: "Email" },
  { id: "profession", label: "Profession" },
  { id: "actions", label: "Actions" },
];

interface SortableHeaderProps {
  label: string;
  field: ParentSortField;
  sortBy: ParentSortField;
  sortDirection: SortDirection;
  onSortChange: (field: ParentSortField, direction: SortDirection) => void;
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

interface ParentsTableProps {
  data: Parent[];
  sortBy: ParentSortField;
  sortDirection: SortDirection;
  onSortChange: (field: ParentSortField, direction: SortDirection) => void;
}

export function ParentsTable({ data, sortBy, sortDirection, onSortChange }: ParentsTableProps) {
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

export function ParentsTableSkeleton({ rows = 8 }: { rows?: number }) {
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
