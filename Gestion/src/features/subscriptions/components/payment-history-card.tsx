import { useState } from "react";

import type { Child } from "@/features/children/types/child";
import { PAYMENT_METHOD_LABELS } from "@/features/finance/lib/finance-format";
import type { PaymentMethod } from "@/features/finance/types/finance";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { PaymentHistoryTable, PaymentHistoryTableSkeleton } from "./payment-history-table";
import { useCurrentChildSubscription } from "../hooks/use-current-child-subscription";
import { useSubscriptionPaymentHistory } from "../hooks/use-subscription-payment-history";
import { addDaysToIsoDate, todayIsoDate } from "../lib/subscription-format";

/** Sentinel for "no filter" (rule 52) — never sent to the backend as-is. */
const ALL_METHODS = "ALL" as const;
type MethodFilterValue = PaymentMethod | typeof ALL_METHODS;
const PAYMENT_METHODS: PaymentMethod[] = ["CASH", "BANK_TRANSFER", "CARD", "OTHER"];

type DatePreset = "ALL" | "TODAY" | "WEEK" | "MONTH";

const PRESET_LABELS: Record<DatePreset, string> = {
  ALL: "Tous",
  TODAY: "Aujourd'hui",
  WEEK: "Cette semaine",
  MONTH: "Ce mois",
};

/**
 * Same window definitions as `FinancialStatistics`'s own Daily/Weekly/
 * Monthly cards (Phase 10.7) — "Cette semaine" is a rolling 7-day
 * window ending today, "Ce mois" the current calendar month through
 * today, never a locale-dependent "start of week."
 */
function computeDateRange(preset: DatePreset): { dateFrom?: string; dateTo?: string } {
  if (preset === "ALL") return {};
  const today = todayIsoDate();
  if (preset === "TODAY") return { dateFrom: today, dateTo: today };
  if (preset === "WEEK") return { dateFrom: addDaysToIsoDate(today, -6), dateTo: today };
  const [year, month] = today.split("-");
  return { dateFrom: `${year}-${month}-01`, dateTo: today };
}

interface PaymentHistoryCardProps {
  child: Child;
}

/**
 * "Historique des paiements" section (Phase 10.7.2) — a new sibling to
 * `ChildPaymentSection` on the Child Profile, listing every payment
 * ever registered against the *current* subscription (never a second
 * subscription's own history — see `useSubscriptionPaymentHistory`'s
 * own scoping). Resolves "the current subscription" via the *existing*
 * `useCurrentChildSubscription` hook — the same one
 * `ChildSubscriptionSection`/`ChildPaymentSection` already call
 * independently, rather than threading the id down as a prop, so this
 * component stays self-contained. Date-range presets (Aujourd'hui/
 * Cette semaine/Ce mois, this phase's own spec wording) and a
 * payment-method filter, both applied server-side by reusing the
 * existing `list_financial_transactions_command` unchanged.
 */
export function PaymentHistoryCard({ child }: PaymentHistoryCardProps) {
  const [methodFilter, setMethodFilter] = useState<MethodFilterValue>(ALL_METHODS);
  const [datePreset, setDatePreset] = useState<DatePreset>("ALL");

  const { subscription } = useCurrentChildSubscription(child.id);
  const { dateFrom, dateTo } = computeDateRange(datePreset);
  const { payments, loading, error } = useSubscriptionPaymentHistory(subscription?.id ?? null, {
    paymentMethod: methodFilter === ALL_METHODS ? undefined : methodFilter,
    dateFrom,
    dateTo,
  });

  return (
    <Card>
      <CardHeader>
        <CardTitle>Historique des paiements</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-4">
        <div className="flex flex-wrap items-center gap-2">
          <div className="flex flex-wrap gap-1.5">
            {(Object.keys(PRESET_LABELS) as DatePreset[]).map((preset) => (
              <Button
                key={preset}
                size="sm"
                variant={datePreset === preset ? "default" : "outline"}
                onClick={() => setDatePreset(preset)}
              >
                {PRESET_LABELS[preset]}
              </Button>
            ))}
          </div>

          <Select value={methodFilter} onValueChange={(value) => setMethodFilter(value as MethodFilterValue)}>
            <SelectTrigger className="w-full sm:w-48" aria-label="Filtrer par méthode de paiement">
              <SelectValue placeholder="Toutes les méthodes">
                {(value: MethodFilterValue) => (value === ALL_METHODS ? "Toutes les méthodes" : PAYMENT_METHOD_LABELS[value])}
              </SelectValue>
            </SelectTrigger>
            <SelectContent>
              <SelectItem value={ALL_METHODS}>Toutes les méthodes</SelectItem>
              {PAYMENT_METHODS.map((method) => (
                <SelectItem key={method} value={method}>
                  {PAYMENT_METHOD_LABELS[method]}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>

        {loading ? (
          <PaymentHistoryTableSkeleton />
        ) : error ? (
          <p className="text-sm text-destructive">Impossible de charger l'historique des paiements.</p>
        ) : payments.length === 0 ? (
          <p className="text-sm text-muted-foreground">Aucun paiement enregistré pour cet abonnement.</p>
        ) : (
          <div className="overflow-auto rounded-md border border-border">
            <PaymentHistoryTable payments={payments} />
          </div>
        )}
      </CardContent>
    </Card>
  );
}
