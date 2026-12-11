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

import { EmployeeStatusBadge } from "./employee-status-badge";
import { EMPLOYEE_TYPE_LABELS } from "../lib/employee-format";
import type { Employee, EmployeeSortField, SortDirection } from "../types/employee";

/**
 * "Voir" links to `/employees/:id`, "Modifier" to `/employees/:id/edit"
 * — both real from the start (unlike the Parents module's phased
 * rollout across several steps), matching `ChildRowActions`'s exact
 * `Eye`/`Pencil` pattern (rule 61). "Modifier" is hidden without
 * `EMPLOYEES` `can_manage` (Phase 16.1).
 */
function EmployeeRowActions({ employee }: { employee: Employee }) {
  const { manage } = usePermission("EMPLOYEES");
  const fullName = `${employee.first_name} ${employee.last_name}`;

  return (
    <div className="flex items-center gap-1.5 whitespace-nowrap">
      <Button
        variant="outline"
        size="sm"
        render={<Link to={`/employees/${employee.id}`} />}
        aria-label={`Voir la fiche de ${fullName}`}
      >
        <Eye />
        Voir
      </Button>
      {manage && (
        <Button
          variant="default"
          size="sm"
          render={<Link to={`/employees/${employee.id}/edit`} />}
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
const columns: LegacyColumnDef<Employee>[] = [
  {
    accessorKey: "last_name",
    header: "Nom",
    cell: (info) => (
      <span className="font-medium text-foreground">{info.getValue<string>()}</span>
    ),
  },
  {
    accessorKey: "first_name",
    header: "Prénom",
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
    accessorKey: "employee_type",
    header: "Type",
    cell: (info) => EMPLOYEE_TYPE_LABELS[info.getValue<Employee["employee_type"]>()],
  },
  {
    accessorKey: "status",
    header: "Statut",
    cell: (info) => <EmployeeStatusBadge status={info.getValue<Employee["status"]>()} />,
  },
  {
    id: "actions",
    header: "Actions",
    cell: (info) => <EmployeeRowActions employee={info.row.original} />,
  },
];

/**
 * Static header labels rendered ourselves (not via TanStack's header
 * render path), since sorting is entirely server-side — same convention
 * as `ParentsTable`/`ChildrenTable`.
 */
const HEADER_CONFIG: { id: string; label: string; sortField?: EmployeeSortField }[] = [
  { id: "last_name", label: "Nom", sortField: "last_name" },
  { id: "first_name", label: "Prénom", sortField: "first_name" },
  { id: "phone", label: "Téléphone", sortField: "phone" },
  { id: "email", label: "Email" },
  { id: "employee_type", label: "Type", sortField: "employee_type" },
  { id: "status", label: "Statut", sortField: "status" },
  { id: "actions", label: "Actions" },
];

interface SortableHeaderProps {
  label: string;
  field: EmployeeSortField;
  sortBy: EmployeeSortField;
  sortDirection: SortDirection;
  onSortChange: (field: EmployeeSortField, direction: SortDirection) => void;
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

interface EmployeesTableProps {
  data: Employee[];
  sortBy: EmployeeSortField;
  sortDirection: SortDirection;
  onSortChange: (field: EmployeeSortField, direction: SortDirection) => void;
}

export function EmployeesTable({ data, sortBy, sortDirection, onSortChange }: EmployeesTableProps) {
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

export function EmployeesTableSkeleton({ rows = 8 }: { rows?: number }) {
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
