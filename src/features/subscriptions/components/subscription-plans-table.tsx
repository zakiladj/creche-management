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

import { DeleteSubscriptionPlanDialog } from "./delete-subscription-plan-dialog";
import { DAY_TYPE_LABELS, SUBSCRIPTION_TYPE_LABELS, formatPriceFr } from "../lib/subscription-format";
import type { SortDirection, SubscriptionPlan, SubscriptionPlanSortField } from "../types/subscription";

/**
 * "Voir"/"Modifier" real from the start (rule 61's `Eye`/`Pencil`
 * convention), plus "Supprimer" (`DeleteSubscriptionPlanDialog`) — the
 * first table in this app with a working third, destructive row
 * action (every prior module's own `useDeleteX` hook existed with no
 * consumer yet). Three inline buttons, not a dropdown: rule 60's own
 * "not for a small, fixed pair" wording draws the line at a *pair*,
 * and this project has no precedented dropdown-menu row-actions
 * pattern to reuse instead of inventing one for just this table.
 * "Modifier"/"Supprimer" are both MANAGE actions, hidden together
 * without `SUBSCRIPTIONS` `can_manage` (Phase 16.1).
 */
function SubscriptionPlanRowActions({ plan, onDeleted }: { plan: SubscriptionPlan; onDeleted: () => void }) {
  const { manage } = usePermission("SUBSCRIPTIONS");
  return (
    <div className="flex items-center gap-1.5 whitespace-nowrap">
      <Button
        variant="outline"
        size="sm"
        render={<Link to={`/subscriptions/plans/${plan.id}`} />}
        aria-label={`Voir la fiche de ${plan.title}`}
      >
        <Eye />
        Voir
      </Button>
      {manage && (
        <>
          <Button
            variant="default"
            size="sm"
            render={<Link to={`/subscriptions/plans/${plan.id}/edit`} />}
            aria-label={`Modifier ${plan.title}`}
          >
            <Pencil />
            Modifier
          </Button>
          <DeleteSubscriptionPlanDialog plan={plan} onDeleted={onDeleted} />
        </>
      )}
    </div>
  );
}

/** Static header labels rendered ourselves (not via TanStack's header render path), since sorting is entirely server-side — same convention as `ClassesTable`. */
const HEADER_CONFIG: { id: string; label: string; sortField?: SubscriptionPlanSortField }[] = [
  { id: "title", label: "Nom", sortField: "title" },
  { id: "subscription_type", label: "Type", sortField: "subscription_type" },
  { id: "day_type", label: "Journée" },
  { id: "duration_days", label: "Durée", sortField: "duration_days" },
  { id: "price", label: "Prix", sortField: "price" },
  { id: "actions", label: "Actions" },
];

interface SortableHeaderProps {
  label: string;
  field: SubscriptionPlanSortField;
  sortBy: SubscriptionPlanSortField;
  sortDirection: SortDirection;
  onSortChange: (field: SubscriptionPlanSortField, direction: SortDirection) => void;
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

interface SubscriptionPlansTableProps {
  data: SubscriptionPlan[];
  sortBy: SubscriptionPlanSortField;
  sortDirection: SortDirection;
  onSortChange: (field: SubscriptionPlanSortField, direction: SortDirection) => void;
  onDeleted: () => void;
}

export function SubscriptionPlansTable({ data, sortBy, sortDirection, onSortChange, onDeleted }: SubscriptionPlansTableProps) {
  const columns: LegacyColumnDef<SubscriptionPlan>[] = [
    {
      accessorKey: "title",
      header: "Nom",
      cell: (info) => <span className="font-medium text-foreground">{info.getValue<string>()}</span>,
    },
    {
      accessorKey: "subscription_type",
      header: "Type",
      cell: (info) => SUBSCRIPTION_TYPE_LABELS[info.getValue<SubscriptionPlan["subscription_type"]>()],
    },
    {
      accessorKey: "day_type",
      header: "Journée",
      cell: (info) => DAY_TYPE_LABELS[info.getValue<SubscriptionPlan["day_type"]>()],
    },
    {
      accessorKey: "duration_days",
      header: "Durée",
      cell: (info) => `${info.getValue<number>()} jours`,
    },
    {
      accessorKey: "price",
      header: "Prix",
      cell: (info) => formatPriceFr(info.getValue<number>()),
    },
    {
      id: "actions",
      header: "Actions",
      cell: (info) => <SubscriptionPlanRowActions plan={info.row.original} onDeleted={onDeleted} />,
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

export function SubscriptionPlansTableSkeleton({ rows = 8 }: { rows?: number }) {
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
