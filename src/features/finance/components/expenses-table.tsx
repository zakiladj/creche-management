import { Eye, Paperclip, Pencil, Ban } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

import { EXPENSE_STATUS_LABELS } from "../lib/expense-format";
import { formatDateFr, formatPriceFr } from "../lib/finance-format";
import type { Expense } from "../types/expense";

const HEADER_LABELS = ["Référence", "Date", "Catégorie", "Libellé", "Fournisseur", "Montant", "Facture", "Statut", "Actions"];

interface ExpensesTableProps {
  data: Expense[];
  canManage: boolean;
  onEdit: (expense: Expense) => void;
  onCancel: (expense: Expense) => void;
  onViewInvoice: (expense: Expense) => void;
}

/**
 * Charges list. Row actions are visible buttons (rule 60) with the
 * project's icon convention (rule 61): `Eye` views (the invoice),
 * `Pencil` edits, and the destructive "Annuler" is the only red action
 * (rule 62). A cancelled charge stays listed (struck through, muted)
 * and offers only "view invoice".
 */
export function ExpensesTable({ data, canManage, onEdit, onCancel, onViewInvoice }: ExpensesTableProps) {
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
        {data.map((expense) => {
          const cancelled = expense.status === "CANCELLED";
          return (
            <TableRow key={expense.id} className={cancelled ? "text-muted-foreground" : undefined}>
              <TableCell className="whitespace-nowrap font-medium">{expense.reference}</TableCell>
              <TableCell className="whitespace-nowrap">{formatDateFr(expense.expense_date)}</TableCell>
              <TableCell>
                {expense.category_name ?? "—"}
                {expense.category_name && !expense.category_is_active ? <span className="text-xs text-muted-foreground"> (inactive)</span> : null}
              </TableCell>
              <TableCell className={`max-w-48 truncate ${cancelled ? "line-through" : "text-foreground"}`} title={expense.label}>
                {expense.label}
              </TableCell>
              <TableCell className="max-w-36 truncate" title={expense.supplier ?? undefined}>
                {expense.supplier ?? "—"}
              </TableCell>
              <TableCell className={`whitespace-nowrap font-medium ${cancelled ? "line-through" : "text-foreground"}`}>{formatPriceFr(expense.amount)}</TableCell>
              <TableCell>
                {expense.has_attachment ? (
                  <span className="flex items-center gap-1 text-xs" title={expense.attachment_name ?? undefined}>
                    <Paperclip className="size-3.5" />
                    Jointe
                  </span>
                ) : (
                  "—"
                )}
              </TableCell>
              <TableCell>
                <Badge variant={cancelled ? "secondary" : "success"}>{EXPENSE_STATUS_LABELS[expense.status]}</Badge>
              </TableCell>
              <TableCell>
                <div className="flex gap-1.5">
                  {expense.has_attachment ? (
                    <Button variant="outline" size="sm" onClick={() => onViewInvoice(expense)} aria-label={`Voir la facture de ${expense.reference}`}>
                      <Eye />
                      Voir
                    </Button>
                  ) : null}
                  {canManage && !cancelled ? (
                    <>
                      <Button variant="outline" size="sm" onClick={() => onEdit(expense)} aria-label={`Modifier ${expense.reference}`}>
                        <Pencil />
                        Modifier
                      </Button>
                      <Button variant="destructive" size="sm" onClick={() => onCancel(expense)} aria-label={`Annuler ${expense.reference}`}>
                        <Ban />
                        Annuler
                      </Button>
                    </>
                  ) : null}
                </div>
              </TableCell>
            </TableRow>
          );
        })}
      </TableBody>
    </Table>
  );
}

export function ExpensesTableSkeleton({ rows = 8 }: { rows?: number }) {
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
