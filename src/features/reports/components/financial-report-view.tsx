import { useMemo, useState } from "react";
import { PiggyBank } from "lucide-react";

import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

import type { Child } from "@/features/children/types/child";
import { PAYMENT_METHOD_LABELS, TRANSACTION_TYPE_LABELS } from "@/features/finance/lib/finance-format";
import type { PaymentMethod, TransactionType } from "@/features/finance/types/finance";
import { DAY_TYPE_LABELS } from "@/features/subscriptions/lib/subscription-format";
import type { DayType } from "@/features/subscriptions/types/subscription";

import { AttendanceReportPagination } from "./attendance-report-pagination";
import { ChildSearchSelect } from "./child-search-select";
import { ExpenseBreakdownCard } from "./expense-breakdown-card";
import { FinancialReportSummaryCards } from "./financial-report-summary-cards";
import { FinancialReportTable, FinancialReportTableSkeleton } from "./financial-report-table";
import { FinancialTrendChart, FinancialTrendChartSkeleton } from "./financial-trend-chart";
import { PeriodPresetSelector } from "./period-preset-selector";
import { RevenueCompositionChart, RevenueCompositionChartSkeleton } from "./revenue-composition-chart";
import { useClassesForSelection } from "../hooks/use-classes-for-selection";
import { useExpenseBreakdown } from "../hooks/use-expense-breakdown";
import { useFinancialReportList } from "../hooks/use-financial-report-list";
import { useFinancialReportSummary } from "../hooks/use-financial-report-summary";
import { useFinancialTrend } from "../hooks/use-financial-trend";
import { useRevenueByClass } from "../hooks/use-revenue-by-class";
import { useRevenueByPaymentMethod } from "../hooks/use-revenue-by-payment-method";
import { useSubscriptionPlansForSelection } from "../hooks/use-subscription-plans-for-selection";
import { resolvePeriodPreset, type PeriodPreset } from "../lib/period-presets";
import { NOT_RECORDED_FR } from "../lib/subscription-payment-report-format";
import type { FinancialReportFilterInput, FinancialReportListInput } from "../types/financial-report";

const ALL = "ALL" as const;
type ClassFilterValue = number | typeof ALL;
type PlanFilterValue = number | typeof ALL;
type DayTypeFilterValue = DayType | typeof ALL;
type PaymentMethodFilterValue = PaymentMethod | typeof ALL;
type TransactionTypeFilterValue = TransactionType | typeof ALL;

const DEFAULT_PAGE_SIZE = 25;
const PAYMENT_METHODS: PaymentMethod[] = ["CASH", "BANK_TRANSFER", "CARD", "OTHER"];

/**
 * Financial Analytics report ("Finances") — a period-bound view of
 * every `financial_transactions` row (both `REVENUE` and `EXPENSE`,
 * every `source_type`), with a trend chart and two revenue-composition
 * charts. Read-only — nothing here can mutate a transaction. Unlike
 * the Subscription/Payment reports, a concrete period is *always*
 * required (the trend chart has no sensible default range), so this
 * view never lets the backend see a `null` date range.
 */
export function FinancialReportView() {
  const [preset, setPreset] = useState<PeriodPreset>("THIS_MONTH");
  const [selectedDate, setSelectedDate] = useState("");
  const [customFrom, setCustomFrom] = useState("");
  const [customTo, setCustomTo] = useState("");
  const [transactionType, setTransactionType] = useState<TransactionTypeFilterValue>(ALL);
  const [classId, setClassId] = useState<ClassFilterValue>(ALL);
  const [planId, setPlanId] = useState<PlanFilterValue>(ALL);
  const [dayType, setDayType] = useState<DayTypeFilterValue>(ALL);
  const [paymentMethod, setPaymentMethod] = useState<PaymentMethodFilterValue>(ALL);
  const [selectedChild, setSelectedChild] = useState<Child | null>(null);
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);

  const { classes, loading: classesLoading } = useClassesForSelection();
  const { plans, loading: plansLoading } = useSubscriptionPlansForSelection();

  const dateRange = useMemo(() => resolvePeriodPreset(preset, { selectedDate, customFrom, customTo }), [preset, selectedDate, customFrom, customTo]);

  function resetPage() {
    setPage(1);
  }

  const baseFilters = useMemo<FinancialReportFilterInput>(
    () => ({
      transaction_type: transactionType === ALL ? undefined : transactionType,
      class_id: classId === ALL ? undefined : classId,
      subscription_plan_id: planId === ALL ? undefined : planId,
      day_type: dayType === ALL ? undefined : dayType,
      payment_method: paymentMethod === ALL ? undefined : paymentMethod,
      child_id: selectedChild?.id,
      date_from: dateRange?.date_from,
      date_to: dateRange?.date_to,
    }),
    [transactionType, classId, planId, dayType, paymentMethod, selectedChild, dateRange],
  );

  const isReady = dateRange !== null;

  const { summary, loading: summaryLoading, error: summaryError, reload: reloadSummary } = useFinancialReportSummary(baseFilters);
  const { trend, loading: trendLoading, error: trendError, reload: reloadTrend } = useFinancialTrend(baseFilters);
  const { buckets: paymentMethodBuckets, loading: paymentMethodLoading } = useRevenueByPaymentMethod(baseFilters);
  const { buckets: classBuckets, loading: classBucketsLoading } = useRevenueByClass(baseFilters);

  // Charges (expenses) have no class / plan / child / payment method, so
  // any of those filters — or a revenue-only type filter — structurally
  // matches none of them; the breakdown then says so instead of showing
  // a misleading empty state.
  const breakdownApplicable =
    transactionType !== "REVENUE" && classId === ALL && planId === ALL && dayType === ALL && paymentMethod === ALL && selectedChild === null;
  const breakdownParams = useMemo(() => ({ date_from: dateRange?.date_from, date_to: dateRange?.date_to }), [dateRange]);
  const {
    buckets: expenseBuckets,
    loading: expenseBucketsLoading,
    error: expenseBucketsError,
    reload: reloadExpenseBuckets,
  } = useExpenseBreakdown(breakdownParams, isReady && breakdownApplicable);

  const listParams = useMemo<FinancialReportListInput>(
    () => ({ ...baseFilters, page, page_size: pageSize, sort_by: "entry_date", sort_direction: "DESC" }),
    [baseFilters, page, pageSize],
  );
  const { data, loading: listLoading, error: listError, reload: reloadList } = useFinancialReportList(listParams);

  const hasResults = (data?.items.length ?? 0) > 0;
  const isInitialLoad = listLoading && data === null;

  return (
    <div className="flex flex-col gap-4">
      <Card>
        <CardContent className="flex flex-col gap-4">
          <div className="flex flex-col gap-1.5">
            <Label>Période</Label>
            <PeriodPresetSelector
              idPrefix="financial-report"
              preset={preset}
              onPresetChange={(value) => { setPreset(value); resetPage(); }}
              selectedDate={selectedDate}
              onSelectedDateChange={(value) => { setSelectedDate(value); resetPage(); }}
              customFrom={customFrom}
              onCustomFromChange={(value) => { setCustomFrom(value); resetPage(); }}
              customTo={customTo}
              onCustomToChange={(value) => { setCustomTo(value); resetPage(); }}
            />
          </div>

          <div className="flex flex-col gap-4 sm:flex-row sm:items-end sm:flex-wrap">
            <div className="flex flex-1 flex-col gap-1.5 sm:min-w-40">
              <Label htmlFor="financial-report-type">Type de transaction</Label>
              <Select value={transactionType} onValueChange={(value) => { setTransactionType(value as TransactionTypeFilterValue); resetPage(); }}>
                <SelectTrigger id="financial-report-type" className="w-full">
                  <SelectValue placeholder="Tous">{(value: TransactionTypeFilterValue) => (value === ALL ? "Tous" : TRANSACTION_TYPE_LABELS[value])}</SelectValue>
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={ALL}>Tous</SelectItem>
                  <SelectItem value="REVENUE">{TRANSACTION_TYPE_LABELS.REVENUE}</SelectItem>
                  <SelectItem value="EXPENSE">{TRANSACTION_TYPE_LABELS.EXPENSE}</SelectItem>
                </SelectContent>
              </Select>
            </div>

            <div className="flex flex-1 flex-col gap-1.5 sm:min-w-44">
              <Label htmlFor="financial-report-class">Classe</Label>
              <Select value={String(classId)} onValueChange={(value) => { setClassId(value === ALL ? ALL : Number(value)); resetPage(); }}>
                <SelectTrigger id="financial-report-class" className="w-full" disabled={classesLoading}>
                  <SelectValue placeholder="Toutes les classes">
                    {(raw: string) => (raw === ALL ? "Toutes les classes" : classes.find((klass) => String(klass.id) === raw)?.name ?? "Toutes les classes")}
                  </SelectValue>
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={ALL}>Toutes les classes</SelectItem>
                  {classes.map((klass) => (
                    <SelectItem key={klass.id} value={String(klass.id)}>
                      {klass.name}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>

            <div className="flex flex-1 flex-col gap-1.5 sm:min-w-44">
              <Label htmlFor="financial-report-plan">Formule d'abonnement</Label>
              <Select value={String(planId)} onValueChange={(value) => { setPlanId(value === ALL ? ALL : Number(value)); resetPage(); }}>
                <SelectTrigger id="financial-report-plan" className="w-full" disabled={plansLoading}>
                  <SelectValue placeholder="Toutes">{(raw: string) => (raw === ALL ? "Toutes" : plans.find((plan) => String(plan.id) === raw)?.title ?? "Toutes")}</SelectValue>
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={ALL}>Toutes</SelectItem>
                  {plans.map((plan) => (
                    <SelectItem key={plan.id} value={String(plan.id)}>
                      {plan.title}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>

            <div className="flex flex-1 flex-col gap-1.5 sm:min-w-40">
              <Label htmlFor="financial-report-day-type">Type de journée</Label>
              <Select value={dayType} onValueChange={(value) => { setDayType(value as DayTypeFilterValue); resetPage(); }}>
                <SelectTrigger id="financial-report-day-type" className="w-full">
                  <SelectValue placeholder="Tous">{(value: DayTypeFilterValue) => (value === ALL ? "Tous" : DAY_TYPE_LABELS[value])}</SelectValue>
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={ALL}>Tous</SelectItem>
                  <SelectItem value="HALF_DAY">{DAY_TYPE_LABELS.HALF_DAY}</SelectItem>
                  <SelectItem value="FULL_DAY">{DAY_TYPE_LABELS.FULL_DAY}</SelectItem>
                </SelectContent>
              </Select>
            </div>

            <div className="flex flex-1 flex-col gap-1.5 sm:min-w-40">
              <Label htmlFor="financial-report-payment-method">Mode de paiement</Label>
              <Select value={paymentMethod} onValueChange={(value) => { setPaymentMethod(value as PaymentMethodFilterValue); resetPage(); }}>
                <SelectTrigger id="financial-report-payment-method" className="w-full">
                  <SelectValue placeholder="Tous">{(value: PaymentMethodFilterValue) => (value === ALL ? "Tous" : PAYMENT_METHOD_LABELS[value])}</SelectValue>
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={ALL}>Tous</SelectItem>
                  {PAYMENT_METHODS.map((method) => (
                    <SelectItem key={method} value={method}>
                      {PAYMENT_METHOD_LABELS[method]}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label>Enfant (optionnel)</Label>
            <ChildSearchSelect onSelect={(child) => { setSelectedChild(child); resetPage(); }} />
            {selectedChild ? (
              <div className="flex items-center gap-2">
                <p className="text-sm text-muted-foreground">
                  Filtré sur : <span className="font-medium text-foreground">{selectedChild.first_name} {selectedChild.last_name}</span>
                </p>
                <Button variant="ghost" size="sm" onClick={() => { setSelectedChild(null); resetPage(); }}>
                  Retirer
                </Button>
              </div>
            ) : null}
          </div>
        </CardContent>
      </Card>

      {!isReady ? (
        <EmptyState icon={PiggyBank} title="Sélectionnez une date" description="Choisissez une date pour cette période avant d'afficher le rapport." />
      ) : (
        <>
          {summaryError ? (
            <ErrorState title="Impossible de charger le résumé." description={summaryError} onRetry={reloadSummary} />
          ) : !summaryLoading && summary ? (
            <FinancialReportSummaryCards summary={summary} />
          ) : null}

          <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
            <Card className="lg:col-span-2">
              <CardContent>
                <h3 className="mb-3 text-sm font-medium text-foreground">Évolution financière</h3>
                {trendError ? (
                  <ErrorState title="Impossible de charger le graphique." description={trendError} onRetry={reloadTrend} />
                ) : trendLoading || !trend ? (
                  <FinancialTrendChartSkeleton />
                ) : trend.points.every((point) => point.revenue === 0 && point.expenses === 0) ? (
                  <EmptyState icon={PiggyBank} title="Aucune donnée" description="Aucune transaction sur cette période." />
                ) : (
                  <FinancialTrendChart trend={trend} />
                )}
              </CardContent>
            </Card>

            <Card>
              <CardContent>
                <h3 className="mb-3 text-sm font-medium text-foreground">Répartition des recettes par mode de paiement</h3>
                {paymentMethodLoading || !paymentMethodBuckets ? (
                  <RevenueCompositionChartSkeleton />
                ) : paymentMethodBuckets.length === 0 ? (
                  <EmptyState icon={PiggyBank} title="Aucune recette" description="Aucune recette sur cette période." />
                ) : (
                  <RevenueCompositionChart
                    labels={paymentMethodBuckets.map((bucket) => (bucket.payment_method ? PAYMENT_METHOD_LABELS[bucket.payment_method] : NOT_RECORDED_FR))}
                    values={paymentMethodBuckets.map((bucket) => bucket.revenue)}
                  />
                )}
              </CardContent>
            </Card>

            <Card>
              <CardContent>
                <h3 className="mb-3 text-sm font-medium text-foreground">Recettes par classe</h3>
                {classBucketsLoading || !classBuckets ? (
                  <RevenueCompositionChartSkeleton />
                ) : classBuckets.length === 0 ? (
                  <EmptyState icon={PiggyBank} title="Aucune recette" description="Aucune recette sur cette période." />
                ) : (
                  <RevenueCompositionChart
                    labels={classBuckets.map((bucket) => bucket.class_name ?? NOT_RECORDED_FR)}
                    values={classBuckets.map((bucket) => bucket.revenue)}
                  />
                )}
              </CardContent>
            </Card>
          </div>

          <ExpenseBreakdownCard
            buckets={expenseBuckets}
            loading={expenseBucketsLoading}
            error={expenseBucketsError}
            onRetry={reloadExpenseBuckets}
            applicable={breakdownApplicable}
          />

          <Card>
            <CardContent className="flex flex-col gap-4">
              {listError ? (
                <ErrorState title="Impossible de charger le rapport financier." description={listError} onRetry={reloadList} />
              ) : isInitialLoad ? (
                <FinancialReportTableSkeleton rows={pageSize > 8 ? 8 : pageSize} />
              ) : !hasResults ? (
                <EmptyState icon={PiggyBank} title="Aucune transaction" description="Aucune transaction ne correspond à ces filtres." />
              ) : (
                <div className={listLoading ? "opacity-60 transition-opacity" : "transition-opacity"}>
                  <FinancialReportTable data={data!.items} />
                  <AttendanceReportPagination
                    page={data!.page}
                    pageSize={data!.page_size}
                    totalItems={data!.total_items}
                    totalPages={data!.total_pages}
                    onPageChange={setPage}
                    onPageSizeChange={(nextPageSize) => { setPageSize(nextPageSize); resetPage(); }}
                  />
                </div>
              )}
            </CardContent>
          </Card>
        </>
      )}
    </div>
  );
}
