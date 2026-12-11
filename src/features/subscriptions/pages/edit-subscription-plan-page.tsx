import { useState } from "react";
import { useNavigate, useParams } from "react-router";
import { ArrowLeft, CreditCard } from "lucide-react";
import { toast } from "sonner";

import { PageHeader } from "@/components/page-header";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";

import { SubscriptionPlanForm } from "../components/subscription-plan-form";
import { useSubscriptionPlan } from "../hooks/use-subscription-plan";
import { useUpdateSubscriptionPlan } from "../hooks/use-update-subscription-plan";
import { toSubscriptionPlanFormValues, toSubscriptionPlanMutationInput } from "../lib/subscription-plan-form-mapper";
import type { SubscriptionPlanFormValues } from "../schemas/subscription-plan-schema";
import type { SubscriptionApiError } from "../types/subscription";

function EditPageSkeleton() {
  return (
    <div className="flex max-w-3xl flex-col gap-5">
      <Card>
        <CardContent className="flex flex-col gap-3 pt-4">
          <Skeleton className="h-4 w-40" />
          <Skeleton className="h-8 w-full" />
        </CardContent>
      </Card>
    </div>
  );
}

/**
 * Edit page for a subscription plan (Phase 10.4) — same shape as
 * `EditClassPage`: loads the entity (`useSubscriptionPlan`), pre-fills
 * the shared `SubscriptionPlanForm` via `defaultValues` (rule 50 — the
 * same component `NewSubscriptionPlanPage` already uses, never forked)
 * and calls `useUpdateSubscriptionPlan` on submit.
 */
export function EditSubscriptionPlanPage() {
  const params = useParams<{ id: string }>();
  const planId = Number(params.id);
  const navigate = useNavigate();

  const { plan, loading, error, notFound, reload } = useSubscriptionPlan(planId);
  const { updateSubscriptionPlan } = useUpdateSubscriptionPlan();
  const [submitting, setSubmitting] = useState(false);

  function handleBackToList() {
    navigate("/subscriptions/plans");
  }

  function handleBackToProfile() {
    navigate(`/subscriptions/plans/${planId}`);
  }

  async function handleSubmit(values: SubscriptionPlanFormValues) {
    if (submitting) return; // guards against a double Enter/click before state settles
    setSubmitting(true);

    try {
      await updateSubscriptionPlan(planId, toSubscriptionPlanMutationInput(values));

      toast.success("Abonnement mis à jour avec succès.");
      // Never splice the update into local state by hand: navigating to
      // `/subscriptions/plans/:id` remounts `SubscriptionPlanDetailPage`,
      // whose own `useSubscriptionPlan` re-fetches (rule 54).
      navigate(`/subscriptions/plans/${planId}`);
    } catch (err) {
      console.error("[subscriptions] update_subscription_plan_command failed:", err);
      const apiError = err as Partial<SubscriptionApiError> | undefined;
      if (apiError?.kind === "Validation" && apiError.message) {
        toast.error(apiError.message);
      } else {
        toast.error("Impossible de mettre à jour l'abonnement.");
      }
      setSubmitting(false);
    }
  }

  return (
    <div>
      <Button variant="ghost" size="sm" className="mb-3" onClick={handleBackToProfile}>
        <ArrowLeft className="size-4" />
        Retour à la fiche
      </Button>

      {loading ? (
        <EditPageSkeleton />
      ) : notFound ? (
        <div className="flex flex-col items-center gap-3">
          <EmptyState
            icon={CreditCard}
            title="Abonnement introuvable"
            description="Cet abonnement n'existe pas ou n'est plus disponible."
          />
          <Button variant="outline" size="sm" onClick={handleBackToList}>
            Retour aux formules d'abonnement
          </Button>
        </div>
      ) : error ? (
        <ErrorState
          title="Impossible de charger la fiche de l'abonnement."
          description={error}
          onRetry={reload}
        />
      ) : plan ? (
        <>
          <PageHeader
            title="Modifier l'abonnement"
            subtitle="Mettez à jour les informations de l'abonnement."
          />
          <div className="max-w-3xl">
            <SubscriptionPlanForm
              onSubmit={handleSubmit}
              onCancel={handleBackToProfile}
              submitting={submitting}
              defaultValues={toSubscriptionPlanFormValues(plan)}
            />
          </div>
        </>
      ) : null}
    </div>
  );
}
