import { useMemo, useState } from "react";
import { Receipt } from "lucide-react";

import { PageHeader } from "@/components/page-header";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Card, CardContent } from "@/components/ui/card";

import {
  ALL_CATEGORIES,
  ALL_TYPES,
  FinancialTransactionsFilters,
  type CategoryFilterValue,
  type TypeFilterValue,
} from "../components/financial-transactions-filters";
import { FinancialStatistics } from "../components/financial-statistics";
import { FinancialTransactionsPagination } from "../components/financial-transactions-pagination";
import { FinancialTransactionsTable, FinancialTransactionsTableSkeleton } from "../components/financial-transactions-table";
import { useFinancialCategories } from "../hooks/use-financial-categories";
import { useFinancialStatistics } from "../hooks/use-financial-statistics";
import { useFinancialTransactions } from "../hooks/use-financial-transactions";
import type { FinancialTransactionsListParams } from "../types/finance";

const DEFAULT_PAGE_SIZE = 25;

/**
 * Financial Transactions page (Phase 10.7) at `/finance/transactions`
 * — the crèche's accounting ledger: every revenue/expense event,
 * whatever its origin (a subscription payment today; a future
 * payroll/manual-expense phase's entries later). Read-only this phase
 * — no "add transaction" form was requested, only a filterable list
 * and statistics; every transaction shown here today was created
 * automatically by `registerSubscriptionPayment`.
 */
export function FinancialTransactionsPage() {
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);
  const [transactionType, setTransactionType] = useState<TypeFilterValue>(ALL_TYPES);
  const [categoryId, setCategoryId] = useState<CategoryFilterValue>(ALL_CATEGORIES);
  const [dateFrom, setDateFrom] = useState("");
  const [dateTo, setDateTo] = useState("");

  const { categories, loading: categoriesLoading } = useFinancialCategories();
  const { statistics, loading: statisticsLoading } = useFinancialStatistics();

  const queryParams = useMemo<FinancialTransactionsListParams>(
    () => ({
      page,
      page_size: pageSize,
      transaction_type: transactionType === ALL_TYPES ? undefined : transactionType,
      category_id: categoryId === ALL_CATEGORIES ? undefined : categoryId,
      date_from: dateFrom || undefined,
      date_to: dateTo || undefined,
    }),
    [page, pageSize, transactionType, categoryId, dateFrom, dateTo],
  );

  const { data, loading, error, reload } = useFinancialTransactions(queryParams);

  const isFiltered = transactionType !== ALL_TYPES || categoryId !== ALL_CATEGORIES || dateFrom !== "" || dateTo !== "";
  const hasResults = (data?.items.length ?? 0) > 0;
  const isInitialLoad = loading && data === null;

  function resetPage() {
    setPage(1);
  }

  function handleReset() {
    setTransactionType(ALL_TYPES);
    setCategoryId(ALL_CATEGORIES);
    setDateFrom("");
    setDateTo("");
    setPage(1);
  }

  function handlePageSizeChange(nextPageSize: number) {
    setPageSize(nextPageSize);
    setPage(1);
  }

  return (
    <div>
      <div className="mb-5">
        <PageHeader
          title="Transactions financières"
          subtitle="Historique des revenus et dépenses de votre crèche."
        />
      </div>

      <div className="mb-5">
        <FinancialStatistics statistics={statistics} loading={statisticsLoading} />
      </div>

      <Card>
        <CardContent className="flex flex-col gap-4">
          <FinancialTransactionsFilters
            transactionType={transactionType}
            onTransactionTypeChange={(value) => {
              setTransactionType(value);
              resetPage();
            }}
            categoryId={categoryId}
            onCategoryIdChange={(value) => {
              setCategoryId(value);
              resetPage();
            }}
            categories={categories}
            categoriesLoading={categoriesLoading}
            dateFrom={dateFrom}
            onDateFromChange={(value) => {
              setDateFrom(value);
              resetPage();
            }}
            dateTo={dateTo}
            onDateToChange={(value) => {
              setDateTo(value);
              resetPage();
            }}
            onReset={handleReset}
          />

          {error ? (
            <ErrorState
              title="Impossible de charger les transactions financières."
              description={error}
              onRetry={reload}
            />
          ) : isInitialLoad ? (
            <FinancialTransactionsTableSkeleton rows={pageSize > 8 ? 8 : pageSize} />
          ) : !hasResults ? (
            isFiltered ? (
              <EmptyState icon={Receipt} title="Aucun résultat" description="Modifiez vos filtres." />
            ) : (
              <EmptyState
                icon={Receipt}
                title="Aucune transaction enregistrée"
                description="Les paiements d'abonnement enregistrés apparaîtront ici automatiquement."
              />
            )
          ) : (
            <div className={loading ? "opacity-60 transition-opacity" : "transition-opacity"}>
              <FinancialTransactionsTable data={data!.items} />
              <FinancialTransactionsPagination
                page={data!.page}
                pageSize={data!.page_size}
                totalItems={data!.total_items}
                totalPages={data!.total_pages}
                onPageChange={setPage}
                onPageSizeChange={handlePageSizeChange}
              />
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
