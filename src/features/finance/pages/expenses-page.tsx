import { useEffect, useMemo, useState } from "react";
import { Ban, FolderCog, Loader2, Plus, Receipt, TrendingDown } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { PageHeader } from "@/components/page-header";
import { StatCard } from "@/components/stat-card";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { usePermission } from "@/features/auth/hooks/use-permission";

import { cancelExpense, openExpenseInvoice } from "../api/expenses-api";
import { ExpenseCategoriesDialog } from "../components/expense-categories-dialog";
import { ExpenseFormDialog } from "../components/expense-form-dialog";
import {
  ALL_EXPENSE_CATEGORIES,
  ALL_EXPENSE_STATUSES,
  ExpensesFilters,
  type ExpenseCategoryFilterValue,
  type ExpenseStatusFilterValue,
} from "../components/expenses-filters";
import { ExpensesTable, ExpensesTableSkeleton } from "../components/expenses-table";
import { FinancialTransactionsPagination } from "../components/financial-transactions-pagination";
import { useExpenseCategories } from "../hooks/use-expense-categories";
import { useExpenses } from "../hooks/use-expenses";
import { toExpenseErrorMessage } from "../lib/expense-format";
import { formatPriceFr } from "../lib/finance-format";
import type { Expense, ExpensesListParams } from "../types/expense";

const DEFAULT_PAGE_SIZE = 25;
const SEARCH_DEBOUNCE_MS = 300;

/**
 * "Gestion des charges" (Phase 18) at `/finance/expenses` — the
 * crèche's expenses, a view over the same ledger the revenue reports
 * read (a charge is an EXPENSE `financial_transactions` row). Search,
 * filtering, sorting, pagination and the totals are all computed in
 * SQLite; a cancelled charge stays listed but is excluded from every
 * total. Mutations need `FINANCE` manage rights (backend-enforced; the
 * buttons are only hidden here for clarity).
 */
export function ExpensesPage() {
  const { manage: canManage } = usePermission("FINANCE");
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);
  const [searchInput, setSearchInput] = useState("");
  const [search, setSearch] = useState("");
  const [categoryId, setCategoryId] = useState<ExpenseCategoryFilterValue>(ALL_EXPENSE_CATEGORIES);
  const [status, setStatus] = useState<ExpenseStatusFilterValue>(ALL_EXPENSE_STATUSES);
  const [dateFrom, setDateFrom] = useState("");
  const [dateTo, setDateTo] = useState("");

  const [formOpen, setFormOpen] = useState(false);
  const [editing, setEditing] = useState<Expense | null>(null);
  const [categoriesOpen, setCategoriesOpen] = useState(false);
  const [cancelTarget, setCancelTarget] = useState<Expense | null>(null);
  const [cancelling, setCancelling] = useState(false);

  const { categories, reload: reloadCategories } = useExpenseCategories();

  useEffect(() => {
    const timer = window.setTimeout(() => {
      setSearch(searchInput.trim());
      setPage(1);
    }, SEARCH_DEBOUNCE_MS);
    return () => window.clearTimeout(timer);
  }, [searchInput]);

  const queryParams = useMemo<ExpensesListParams>(
    () => ({
      page,
      page_size: pageSize,
      search: search || undefined,
      category_id: categoryId === ALL_EXPENSE_CATEGORIES ? undefined : categoryId,
      status: status === ALL_EXPENSE_STATUSES ? undefined : status,
      date_from: dateFrom || undefined,
      date_to: dateTo || undefined,
    }),
    [page, pageSize, search, categoryId, status, dateFrom, dateTo],
  );

  const { data, summary, loading, error, reload } = useExpenses(queryParams);

  const isFiltered = search !== "" || categoryId !== ALL_EXPENSE_CATEGORIES || status !== ALL_EXPENSE_STATUSES || dateFrom !== "" || dateTo !== "";
  const hasResults = (data?.items.length ?? 0) > 0;
  const isInitialLoad = loading && data === null;

  function handleReset() {
    setSearchInput("");
    setSearch("");
    setCategoryId(ALL_EXPENSE_CATEGORIES);
    setStatus(ALL_EXPENSE_STATUSES);
    setDateFrom("");
    setDateTo("");
    setPage(1);
  }

  function openCreate() {
    setEditing(null);
    setFormOpen(true);
  }

  function openEdit(expense: Expense) {
    setEditing(expense);
    setFormOpen(true);
  }

  async function handleViewInvoice(expense: Expense) {
    try {
      await openExpenseInvoice(expense.id);
    } catch (err) {
      console.error("[finance] open_expense_invoice_command failed:", err);
      toast.error(toExpenseErrorMessage(err, "La facture n'est plus disponible."));
    }
  }

  async function handleConfirmCancel() {
    if (!cancelTarget || cancelling) return;
    setCancelling(true);
    try {
      await cancelExpense(cancelTarget.id);
      toast.success("Charge annulée.");
      setCancelTarget(null);
      reload();
    } catch (err) {
      console.error("[finance] cancel_expense_command failed:", err);
      toast.error(toExpenseErrorMessage(err, "Impossible d'annuler la charge."));
    } finally {
      setCancelling(false);
    }
  }

  return (
    <div>
      <PageHeader title="Gestion des charges" subtitle="Dépenses de votre crèche, avec leurs factures." />

      <div className="mb-5 flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 sm:w-[28rem]">
          <StatCard icon={TrendingDown} label="Total des charges (filtre actuel)" value={summary ? formatPriceFr(summary.total_amount) : "—"} />
          <StatCard icon={Ban} label="Charges annulées (non comptées)" value={summary ? summary.cancelled_count : "—"} />
        </div>
        <div className="flex gap-2">
          <Button variant="outline" onClick={() => setCategoriesOpen(true)}>
            <FolderCog className="size-3.5" />
            Gérer les catégories
          </Button>
          {canManage ? (
            <Button onClick={openCreate}>
              <Plus className="size-3.5" />
              Nouvelle charge
            </Button>
          ) : null}
        </div>
      </div>

      <Card>
        <CardContent className="flex flex-col gap-4">
          <ExpensesFilters
            search={searchInput}
            onSearchChange={setSearchInput}
            categoryId={categoryId}
            onCategoryIdChange={(value) => {
              setCategoryId(value);
              setPage(1);
            }}
            categories={categories}
            status={status}
            onStatusChange={(value) => {
              setStatus(value);
              setPage(1);
            }}
            dateFrom={dateFrom}
            onDateFromChange={(value) => {
              setDateFrom(value);
              setPage(1);
            }}
            dateTo={dateTo}
            onDateToChange={(value) => {
              setDateTo(value);
              setPage(1);
            }}
            onReset={handleReset}
          />

          {error ? (
            <ErrorState title="Impossible de charger les charges." description={error} onRetry={reload} />
          ) : isInitialLoad ? (
            <ExpensesTableSkeleton rows={pageSize > 8 ? 8 : pageSize} />
          ) : !hasResults ? (
            isFiltered ? (
              <EmptyState icon={Receipt} title="Aucun résultat" description="Modifiez vos filtres." />
            ) : (
              <EmptyState icon={Receipt} title="Aucune charge enregistrée" description="Les charges que vous enregistrez apparaîtront ici." />
            )
          ) : (
            <div className={loading ? "opacity-60 transition-opacity" : "transition-opacity"}>
              <ExpensesTable data={data!.items} canManage={canManage} onEdit={openEdit} onCancel={setCancelTarget} onViewInvoice={(expense) => void handleViewInvoice(expense)} />
              <FinancialTransactionsPagination
                page={data!.page}
                pageSize={data!.page_size}
                totalItems={data!.total_items}
                totalPages={data!.total_pages}
                onPageChange={setPage}
                onPageSizeChange={(next) => {
                  setPageSize(next);
                  setPage(1);
                }}
              />
            </div>
          )}
        </CardContent>
      </Card>

      <ExpenseFormDialog open={formOpen} onOpenChange={setFormOpen} expense={editing} categories={categories} onChanged={reload} />
      <ExpenseCategoriesDialog
        open={categoriesOpen}
        onOpenChange={setCategoriesOpen}
        categories={categories}
        canManage={canManage}
        onChanged={() => {
          reloadCategories();
          reload();
        }}
      />

      <Dialog open={cancelTarget !== null} onOpenChange={(next) => (!next && !cancelling ? setCancelTarget(null) : undefined)}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Annuler cette charge ?</DialogTitle>
            <DialogDescription>
              {cancelTarget ? `${cancelTarget.reference} — ${cancelTarget.label} (${formatPriceFr(cancelTarget.amount)}). ` : ""}
              La charge restera visible dans l'historique mais ne sera plus comptée dans les totaux ni dans les rapports. Cette action est irréversible.
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button variant="outline" onClick={() => setCancelTarget(null)} disabled={cancelling}>
              Retour
            </Button>
            <Button variant="destructive" onClick={() => void handleConfirmCancel()} disabled={cancelling}>
              {cancelling ? <Loader2 className="size-3.5 animate-spin" /> : <Ban className="size-3.5" />}
              Annuler la charge
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
