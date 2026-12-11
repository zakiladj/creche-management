import { RotateCcw, Search } from "lucide-react";

import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";

import { EXPENSE_STATUS_LABELS } from "../lib/expense-format";
import type { ExpenseStatus } from "../types/expense";
import type { FinancialCategory } from "../types/finance";

/** Sentinels for "no filter" (rule 52) — never sent to the backend as-is. */
export const ALL_EXPENSE_CATEGORIES = "ALL" as const;
export type ExpenseCategoryFilterValue = number | typeof ALL_EXPENSE_CATEGORIES;
export const ALL_EXPENSE_STATUSES = "ALL" as const;
export type ExpenseStatusFilterValue = ExpenseStatus | typeof ALL_EXPENSE_STATUSES;

const STATUS_FILTER_LABELS: Record<ExpenseStatusFilterValue, string> = {
  [ALL_EXPENSE_STATUSES]: "Tous les statuts",
  ...EXPENSE_STATUS_LABELS,
};

const CURRENT_YEAR = new Date().getFullYear();

interface ExpensesFiltersProps {
  search: string;
  onSearchChange: (value: string) => void;
  categoryId: ExpenseCategoryFilterValue;
  onCategoryIdChange: (value: ExpenseCategoryFilterValue) => void;
  categories: FinancialCategory[];
  status: ExpenseStatusFilterValue;
  onStatusChange: (value: ExpenseStatusFilterValue) => void;
  dateFrom: string;
  onDateFromChange: (value: string) => void;
  dateTo: string;
  onDateToChange: (value: string) => void;
  onReset: () => void;
}

/** Search + category + status + date-range filters for the Charges page — all sent server-side (rule 44). */
export function ExpensesFilters({
  search,
  onSearchChange,
  categoryId,
  onCategoryIdChange,
  categories,
  status,
  onStatusChange,
  dateFrom,
  onDateFromChange,
  dateTo,
  onDateToChange,
  onReset,
}: ExpensesFiltersProps) {
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
        <div className="relative sm:w-72">
          <Search className="pointer-events-none absolute top-1/2 left-2.5 size-3.5 -translate-y-1/2 text-muted-foreground" />
          <Input
            value={search}
            onChange={(event) => onSearchChange(event.target.value)}
            placeholder="Référence, libellé, fournisseur, n° facture"
            aria-label="Rechercher une charge"
            className="pl-8"
          />
        </div>

        <Select
          value={String(categoryId)}
          onValueChange={(value) => onCategoryIdChange(!value || value === ALL_EXPENSE_CATEGORIES ? ALL_EXPENSE_CATEGORIES : Number(value))}
        >
          <SelectTrigger className="w-full sm:w-52" aria-label="Filtrer par catégorie">
            <SelectValue placeholder="Toutes les catégories">
              {(raw: string) => {
                if (raw === ALL_EXPENSE_CATEGORIES) return "Toutes les catégories";
                return categories.find((category) => String(category.id) === raw)?.name ?? "Toutes les catégories";
              }}
            </SelectValue>
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL_EXPENSE_CATEGORIES}>Toutes les catégories</SelectItem>
            {categories.map((category) => (
              <SelectItem key={category.id} value={String(category.id)}>
                {category.name}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>

        <Select value={status} onValueChange={(value) => onStatusChange((value ?? ALL_EXPENSE_STATUSES) as ExpenseStatusFilterValue)}>
          <SelectTrigger className="w-full sm:w-44" aria-label="Filtrer par statut">
            <SelectValue placeholder="Tous les statuts">{(value: ExpenseStatusFilterValue) => STATUS_FILTER_LABELS[value] ?? "Tous les statuts"}</SelectValue>
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL_EXPENSE_STATUSES}>Tous les statuts</SelectItem>
            <SelectItem value="ACTIVE">{EXPENSE_STATUS_LABELS.ACTIVE}</SelectItem>
            <SelectItem value="CANCELLED">{EXPENSE_STATUS_LABELS.CANCELLED}</SelectItem>
          </SelectContent>
        </Select>

        <Button variant="outline" onClick={onReset} aria-label="Réinitialiser les filtres">
          <RotateCcw className="size-3.5" />
          Réinitialiser
        </Button>
      </div>

      <div className="flex flex-col gap-2">
        <Label>Période — du / au</Label>
        <div className="grid grid-cols-1 gap-2 sm:max-w-md sm:grid-cols-2">
          <FrenchDateSelect idPrefix="expense-filter-date-from" value={dateFrom} onChange={onDateFromChange} minYear={CURRENT_YEAR - 5} maxYear={CURRENT_YEAR + 1} />
          <FrenchDateSelect idPrefix="expense-filter-date-to" value={dateTo} onChange={onDateToChange} minYear={CURRENT_YEAR - 5} maxYear={CURRENT_YEAR + 1} />
        </div>
      </div>
    </div>
  );
}
