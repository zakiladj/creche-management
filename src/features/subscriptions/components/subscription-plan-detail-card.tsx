import type { ReactNode } from "react";

import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

import { DAY_TYPE_LABELS, SUBSCRIPTION_PLAN_STATUS_LABELS, SUBSCRIPTION_TYPE_LABELS, formatPriceFr } from "../lib/subscription-format";
import type { SubscriptionPlan } from "../types/subscription";

function DetailField({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-xs font-medium text-muted-foreground">{label}</span>
      <span className="text-sm text-foreground">{value}</span>
    </div>
  );
}

interface SubscriptionPlanDetailCardProps {
  plan: SubscriptionPlan;
}

/** "Informations de l'abonnement" section of the Subscription Plan profile — same `DetailField` grid pattern already duplicated in `ClassDetailCard`/`EmployeeDetailCard`. */
export function SubscriptionPlanDetailCard({ plan }: SubscriptionPlanDetailCardProps) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>Informations de l'abonnement</CardTitle>
      </CardHeader>
      <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <DetailField label="Titre" value={plan.title} />
        <DetailField label="Type" value={SUBSCRIPTION_TYPE_LABELS[plan.subscription_type]} />
        <DetailField label="Type de journée" value={DAY_TYPE_LABELS[plan.day_type]} />
        <DetailField label="Durée" value={`${plan.duration_days} jours`} />
        <DetailField label="Prix" value={formatPriceFr(plan.price)} />
        <DetailField
          label="Frais inscription"
          value={plan.registration_fee !== null ? formatPriceFr(plan.registration_fee) : "—"}
        />
        <DetailField label="Frais livres" value={plan.books_fee !== null ? formatPriceFr(plan.books_fee) : "—"} />
        <DetailField label="Statut" value={SUBSCRIPTION_PLAN_STATUS_LABELS[plan.status]} />
        <div className="sm:col-span-2">
          <DetailField label="Description" value={plan.description ?? "—"} />
        </div>
      </CardContent>
    </Card>
  );
}
