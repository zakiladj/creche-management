import { useNavigate } from "react-router";
import { ArrowLeft } from "lucide-react";
import { toast } from "sonner";

import { PageHeader } from "@/components/page-header";
import { Button } from "@/components/ui/button";

import { SubscriptionPlanForm } from "../components/subscription-plan-form";
import { useCreateSubscriptionPlan } from "../hooks/use-create-subscription-plan";
import { toSubscriptionPlanMutationInput } from "../lib/subscription-plan-form-mapper";
import type { SubscriptionPlanFormValues } from "../schemas/subscription-plan-schema";
import type { SubscriptionApiError } from "../types/subscription";

/**
 * Create page for a subscription plan — same shape as `NewClassPage`:
 * a page (not a modal), using `useCreateSubscriptionPlan` rather than
 * calling `subscriptions-api.ts` directly.
 */
export function NewSubscriptionPlanPage() {
  const navigate = useNavigate();
  const { createSubscriptionPlan, loading } = useCreateSubscriptionPlan();

  function handleCancel() {
    navigate("/subscriptions/plans");
  }

  async function handleSubmit(values: SubscriptionPlanFormValues) {
    if (loading) return; // guards against a double Enter/click before state settles

    try {
      await createSubscriptionPlan(toSubscriptionPlanMutationInput(values));

      toast.success("Abonnement ajouté avec succès.");
      // Never splice the new plan into local state by hand: navigating
      // back to `/subscriptions/plans` remounts `SubscriptionPlansPage`,
      // whose `useSubscriptionPlans` hook re-fetches (rule 54).
      navigate("/subscriptions/plans");
    } catch (error) {
      console.error("[subscriptions] create_subscription_plan_command failed:", error);
      const apiError = error as Partial<SubscriptionApiError> | undefined;
      if (apiError?.kind === "Validation" && apiError.message) {
        toast.error(apiError.message);
      } else {
        toast.error("Impossible d'enregistrer l'abonnement.");
      }
    }
  }

  return (
    <div>
      <Button variant="ghost" size="sm" className="mb-3" onClick={handleCancel}>
        <ArrowLeft className="size-4" />
        Retour aux formules d'abonnement
      </Button>

      <PageHeader
        title="Ajouter un abonnement"
        subtitle="Créez une nouvelle formule d'abonnement."
      />

      <div className="max-w-3xl">
        <SubscriptionPlanForm onSubmit={handleSubmit} onCancel={handleCancel} submitting={loading} />
      </div>
    </div>
  );
}
