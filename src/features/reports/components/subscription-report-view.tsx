import { useMemo, useState } from "react";
import { CalendarRange } from "lucide-react";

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
import { DAY_TYPE_LABELS } from "@/features/subscriptions/lib/subscription-format";
import type { DayType, PaymentStatus } from "@/features/subscriptions/types/subscription";

import { AttendanceReportPagination } from "./attendance-report-pagination";
import { ChildSearchSelect } from "./child-search-select";
import { PeriodPresetSelector } from "./period-preset-selector";
import { SubscriptionReportSummaryCards } from "./subscription-report-summary-cards";
import { SubscriptionReportTable, SubscriptionReportTableSkeleton } from "./subscription-report-table";
import { useClassesForSelection } from "../hooks/use-classes-for-selection";
import { useSubscriptionPlansForSelection } from "../hooks/use-subscription-plans-for-selection";
import { useSubscriptionReportList } from "../hooks/use-subscription-report-list";
import { useSubscriptionReportSummary } from "../hooks/use-subscription-report-summary";
import { resolvePeriodPreset, type PeriodPreset } from "../lib/period-presets";
import type { SubscriptionReportFilterInput, SubscriptionReportListInput } from "../types/subscription-payment-report";

const ALL = "ALL" as const;
type ClassFilterValue = number | typeof ALL;
type PlanFilterValue = number | typeof ALL;
type DayTypeFilterValue = DayType | typeof ALL;
type PaymentStatusFilterValue = PaymentStatus | typeof ALL;

const DEFAULT_PAGE_SIZE = 25;
const PAYMENT_STATUSES: PaymentStatus[] = ["UNPAID", "PARTIAL", "PAID"];
const PAYMENT_STATUS_LABELS_LOCAL: Record<PaymentStatus, string> = { UNPAID: "Non payé", PARTIAL: "Partiellement payé", PAID: "Payé" };

/**
 * Subscription Report ("Rapport des abonnements") — a date-range
 * -scoped (subscription *activity* overlap, never a transaction date)
 * view of `child_subscriptions`, filterable by class/plan/day type/
 * payment status/child. Read-only — nothing here can mutate a
 * subscription.
 */
export function SubscriptionReportView() {
  const [preset, setPreset] = useState<PeriodPreset>("THIS_MONTH");
  const [selectedDate, setSelectedDate] = useState("");
  const [customFrom, setCustomFrom] = useState("");
  const [customTo, setCustomTo] = useState("");
  const [classId, setClassId] = useState<ClassFilterValue>(ALL);
  const [planId, setPlanId] = useState<PlanFilterValue>(ALL);
  const [dayType, setDayType] = useState<DayTypeFilterValue>(ALL);
  const [paymentStatus, setPaymentStatus] = useState<PaymentStatusFilterValue>(ALL);
  const [selectedChild, setSelectedChild] = useState<Child | null>(null);
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);

  const { classes, loading: classesLoading } = useClassesForSelection();
  const { plans, loading: plansLoading } = useSubscriptionPlansForSelection();

  const dateRange = useMemo(() => resolvePeriodPreset(preset, { selectedDate, customFrom, customTo }), [preset, selectedDate, customFrom, customTo]);

  function resetPage() {
    setPage(1);
  }

  const baseFilters = useMemo<SubscriptionReportFilterInput>(
    () => ({
      class_id: classId === ALL ? undefined : classId,
      subscription_plan_id: planId === ALL ? undefined : planId,
      day_type: dayType === ALL ? undefined : dayType,
      payment_status: paymentStatus === ALL ? undefined : paymentStatus,
      child_id: selectedChild?.id,
      date_from: dateRange?.date_from,
      date_to: dateRange?.date_to,
    }),
    [classId, planId, dayType, paymentStatus, selectedChild, dateRange],
  );

  const { summary, loading: summaryLoading, error: summaryError, reload: reloadSummary } = useSubscriptionReportSummary(baseFilters);

  const listParams = useMemo<SubscriptionReportListInput>(
    () => ({ ...baseFilters, page, page_size: pageSize, sort_by: "start_date", sort_direction: "DESC" }),
    [baseFilters, page, pageSize],
  );
  const { data, loading: listLoading, error: listError, reload: reloadList } = useSubscriptionReportList(listParams);

  const hasResults = (data?.items.length ?? 0) > 0;
  const isInitialLoad = listLoading && data === null;
  const isReady = dateRange !== null;

  return (
    <div className="flex flex-col gap-4">
      <Card>
        <CardContent className="flex flex-col gap-4">
          <div className="flex flex-col gap-1.5">
            <Label>Période (activité de l'abonnement)</Label>
            <PeriodPresetSelector
              idPrefix="subscription-report"
              preset={preset}
              onPresetChange={(value) => {
                setPreset(value);
                resetPage();
              }}
              selectedDate={selectedDate}
              onSelectedDateChange={(value) => {
                setSelectedDate(value);
                resetPage();
              }}
              customFrom={customFrom}
              onCustomFromChange={(value) => {
                setCustomFrom(value);
                resetPage();
              }}
              customTo={customTo}
              onCustomToChange={(value) => {
                setCustomTo(value);
                resetPage();
              }}
            />
          </div>

          <div className="flex flex-col gap-4 sm:flex-row sm:items-end sm:flex-wrap">
            <div className="flex flex-1 flex-col gap-1.5 sm:min-w-44">
              <Label htmlFor="subscription-report-class">Classe</Label>
              <Select value={String(classId)} onValueChange={(value) => { setClassId(value === ALL ? ALL : Number(value)); resetPage(); }}>
                <SelectTrigger id="subscription-report-class" className="w-full" disabled={classesLoading}>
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
              <Label htmlFor="subscription-report-plan">Formule d'abonnement</Label>
              <Select value={String(planId)} onValueChange={(value) => { setPlanId(value === ALL ? ALL : Number(value)); resetPage(); }}>
                <SelectTrigger id="subscription-report-plan" className="w-full" disabled={plansLoading}>
                  <SelectValue placeholder="Toutes">
                    {(raw: string) => (raw === ALL ? "Toutes" : plans.find((plan) => String(plan.id) === raw)?.title ?? "Toutes")}
                  </SelectValue>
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
              <Label htmlFor="subscription-report-day-type">Type de journée</Label>
              <Select value={dayType} onValueChange={(value) => { setDayType(value as DayTypeFilterValue); resetPage(); }}>
                <SelectTrigger id="subscription-report-day-type" className="w-full">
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
              <Label htmlFor="subscription-report-payment-status">Statut de paiement</Label>
              <Select value={paymentStatus} onValueChange={(value) => { setPaymentStatus(value as PaymentStatusFilterValue); resetPage(); }}>
                <SelectTrigger id="subscription-report-payment-status" className="w-full">
                  <SelectValue placeholder="Tous">{(value: PaymentStatusFilterValue) => (value === ALL ? "Tous" : PAYMENT_STATUS_LABELS_LOCAL[value])}</SelectValue>
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={ALL}>Tous</SelectItem>
                  {PAYMENT_STATUSES.map((status) => (
                    <SelectItem key={status} value={status}>
                      {PAYMENT_STATUS_LABELS_LOCAL[status]}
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
        <EmptyState icon={CalendarRange} title="Sélectionnez une date" description="Choisissez une date pour cette période avant d'afficher le rapport." />
      ) : summaryError ? (
        <ErrorState title="Impossible de charger le résumé." description={summaryError} onRetry={reloadSummary} />
      ) : !summaryLoading && summary ? (
        <SubscriptionReportSummaryCards summary={summary} />
      ) : null}

      {isReady ? (
        <Card>
          <CardContent className="flex flex-col gap-4">
            {listError ? (
              <ErrorState title="Impossible de charger le rapport des abonnements." description={listError} onRetry={reloadList} />
            ) : isInitialLoad ? (
              <SubscriptionReportTableSkeleton rows={pageSize > 8 ? 8 : pageSize} />
            ) : !hasResults ? (
              <EmptyState icon={CalendarRange} title="Aucun abonnement" description="Aucun abonnement ne correspond à ces filtres." />
            ) : (
              <div className={listLoading ? "opacity-60 transition-opacity" : "transition-opacity"}>
                <SubscriptionReportTable data={data!.items} />
                <AttendanceReportPagination
                  page={data!.page}
                  pageSize={data!.page_size}
                  totalItems={data!.total_items}
                  totalPages={data!.total_pages}
                  onPageChange={setPage}
                  onPageSizeChange={(nextPageSize) => {
                    setPageSize(nextPageSize);
                    resetPage();
                  }}
                />
              </div>
            )}
          </CardContent>
        </Card>
      ) : null}
    </div>
  );
}
