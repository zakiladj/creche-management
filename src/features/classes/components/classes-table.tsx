import { ArrowDown, ArrowUp, ArrowUpDown, Eye, Pencil } from "lucide-react";
import { Link } from "react-router";
import { flexRender } from "@tanstack/react-table";
import { getCoreRowModel, useLegacyTable, type LegacyColumnDef } from "@tanstack/react-table/legacy";

import type { Employee } from "@/features/employees/types/employee";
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

import type { ClassSortField, ClassWithStats, SortDirection } from "../types/class";

/** "Voir" links to `/groups/:id`, "Modifier" to `/groups/:id/edit` (the URL reuses the existing `navItems` "Groupes" entry — see `App.tsx`) — both real from the start, matching `EmployeeRowActions`'s exact `Eye`/`Pencil` pattern (rule 61). "Modifier" is hidden without `CLASSES` `can_manage` (Phase 16.1). */
function ClassRowActions({ classItem }: { classItem: ClassWithStats }) {
  const { manage } = usePermission("CLASSES");
  return (
    <div className="flex items-center gap-1.5 whitespace-nowrap">
      <Button
        variant="outline"
        size="sm"
        render={<Link to={`/groups/${classItem.id}`} />}
        aria-label={`Voir la fiche de ${classItem.name}`}
      >
        <Eye />
        Voir
      </Button>
      {manage && (
        <Button
          variant="default"
          size="sm"
          render={<Link to={`/groups/${classItem.id}/edit`} />}
          aria-label={`Modifier ${classItem.name}`}
        >
          <Pencil />
          Modifier
        </Button>
      )}
    </div>
  );
}

function teacherName(teachersById: Map<number, Employee>, teacherId: number): string {
  const teacher = teachersById.get(teacherId);
  return teacher ? `${teacher.first_name} ${teacher.last_name}` : "—";
}

/** Static header labels rendered ourselves (not via TanStack's header render path), since sorting is entirely server-side — same convention as `EmployeesTable`. */
const HEADER_CONFIG: { id: string; label: string; sortField?: ClassSortField }[] = [
  { id: "name", label: "Nom", sortField: "name" },
  { id: "level", label: "Niveau", sortField: "level" },
  { id: "teacher", label: "Enseignant(e) responsable" },
  { id: "capacity", label: "Capacité", sortField: "capacity" },
  { id: "children_count", label: "Enfants" },
  { id: "available_places", label: "Places disponibles" },
  { id: "actions", label: "Actions" },
];

interface SortableHeaderProps {
  label: string;
  field: ClassSortField;
  sortBy: ClassSortField;
  sortDirection: SortDirection;
  onSortChange: (field: ClassSortField, direction: SortDirection) => void;
}

function SortableHeader({ label, field, sortBy, sortDirection, onSortChange }: SortableHeaderProps) {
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

interface ClassesTableProps {
  data: ClassWithStats[];
  teachersById: Map<number, Employee>;
  sortBy: ClassSortField;
  sortDirection: SortDirection;
  onSortChange: (field: ClassSortField, direction: SortDirection) => void;
}

export function ClassesTable({ data, teachersById, sortBy, sortDirection, onSortChange }: ClassesTableProps) {
  const columns: LegacyColumnDef<ClassWithStats>[] = [
    {
      accessorKey: "name",
      header: "Nom",
      cell: (info) => <span className="font-medium text-foreground">{info.getValue<string>()}</span>,
    },
    {
      accessorKey: "level",
      header: "Niveau",
    },
    {
      id: "teacher",
      header: "Enseignant(e) responsable",
      cell: (info) => teacherName(teachersById, info.row.original.teacher_id),
    },
    {
      accessorKey: "capacity",
      header: "Capacité",
    },
    {
      accessorKey: "children_count",
      header: "Enfants",
    },
    {
      accessorKey: "available_places",
      header: "Places disponibles",
    },
    {
      id: "actions",
      header: "Actions",
      cell: (info) => <ClassRowActions classItem={info.row.original} />,
    },
  ];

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

export function ClassesTableSkeleton({ rows = 8 }: { rows?: number }) {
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
