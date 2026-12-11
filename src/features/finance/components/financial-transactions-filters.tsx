import { RotateCcw } from "lucide-react";

import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

import { TRANSACTION_TYPE_LABELS } from "../lib/finance-format";
import type { FinancialCategory, TransactionType } from "../types/finance";

/** Sentinel for "no filter" (rule 52) — never sent to the backend as-is. */
export const ALL_TYPES = "ALL" as const;
export type TypeFilterValue = TransactionType | typeof ALL_TYPES;

export const ALL_CATEGORIES = "ALL" as const;
export type CategoryFilterValue = number | typeof ALL_CATEGORIES;

const TYPE_FILTER_LABELS: Record<TypeFilterValue, string> = {
  [ALL_TYPES]: "Tous les types",
  ...TRANSACTION_TYPE_LABELS,
};

const CURRENT_YEAR = new Date().getFullYear();

interface FinancialTransactionsFiltersProps {
  transactionType: TypeFilterValue;
  onTransactionTypeChange: (value: TypeFilterValue) => void;
  categoryId: CategoryFilterValue;
  onCategoryIdChange: (value: CategoryFilterValue) => void;
  categories: FinancialCategory[];
  categoriesLoading: boolean;
  dateFrom: string;
  onDateFromChange: (value: string) => void;
  dateTo: string;
  onDateToChange: (value: string) => void;
  onReset: () => void;
}

/** Date range + Revenue/Expense + Category filters for the Financial Transactions page (Phase 10.7) — all sent server-side (rule 44), combined with pagination by the page itself. */
export function FinancialTransactionsFilters({
  transactionType,
  onTransactionTypeChange,
  categoryId,
  onCategoryIdChange,
  categories,
  categoriesLoading,
  dateFrom,
  onDateFromChange,
  dateTo,
  onDateToChange,
  onReset,
}: FinancialTransactionsFiltersProps) {
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
        <Select value={transactionType} onValueChange={(value) => onTransactionTypeChange(value as TypeFilterValue)}>
          <SelectTrigger className="w-full sm:w-44" aria-label="Filtrer par type">
            <SelectValue placeholder="Tous les types">
              {(value: TypeFilterValue) => TYPE_FILTER_LABELS[value] ?? "Tous les types"}
            </SelectValue>
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL_TYPES}>Tous les types</SelectItem>
            <SelectItem value="REVENUE">{TRANSACTION_TYPE_LABELS.REVENUE}</SelectItem>
            <SelectItem value="EXPENSE">{TRANSACTION_TYPE_LABELS.EXPENSE}</SelectItem>
          </SelectContent>
        </Select>

        <Select
          value={String(categoryId)}
          onValueChange={(value) => onCategoryIdChange(!value || value === ALL_CATEGORIES ? ALL_CATEGORIES : Number(value))}
        >
          <SelectTrigger className="w-full sm:w-52" disabled={categoriesLoading} aria-label="Filtrer par catégorie">
            <SelectValue placeholder="Toutes les catégories">
              {(raw: string) => {
                if (raw === ALL_CATEGORIES) return "Toutes les catégories";
                return categories.find((category) => String(category.id) === raw)?.name ?? "Toutes les catégories";
              }}
            </SelectValue>
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL_CATEGORIES}>Toutes les catégories</SelectItem>
            {categories.map((category) => (
              <SelectItem key={category.id} value={String(category.id)}>
                {category.name}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>

        <Button variant="outline" onClick={onReset} aria-label="Réinitialiser les filtres">
          <RotateCcw className="size-3.5" />
          Réinitialiser
        </Button>
      </div>

      <div className="flex flex-col gap-2">
        <Label>Période — du</Label>
        <div className="grid grid-cols-1 gap-2 sm:grid-cols-2 sm:max-w-md">
          <FrenchDateSelect
            idPrefix="finance-filter-date-from"
            value={dateFrom}
            onChange={onDateFromChange}
            minYear={CURRENT_YEAR - 3}
            maxYear={CURRENT_YEAR + 3}
          />
          <FrenchDateSelect
            idPrefix="finance-filter-date-to"
            value={dateTo}
            onChange={onDateToChange}
            minYear={CURRENT_YEAR - 3}
            maxYear={CURRENT_YEAR + 3}
          />
        </div>
      </div>
    </div>
  );
}
