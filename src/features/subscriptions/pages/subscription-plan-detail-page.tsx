import { useNavigate, useParams } from "react-router";
import { ArrowLeft, CreditCard } from "lucide-react";

import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";

import { SubscriptionPlanDetailCard } from "../components/subscription-plan-detail-card";
import { useSubscriptionPlan } from "../hooks/use-subscription-plan";

function DetailPageSkeleton() {
  return (
    <div className="flex flex-col gap-5">
      <div className="flex items-center gap-4">
        <Skeleton className="size-16 rounded-full" />
        <div className="flex flex-col gap-2">
          <Skeleton className="h-5 w-48" />
          <Skeleton className="h-4 w-32" />
        </div>
      </div>
      <Card>
        <CardContent className="flex flex-col gap-3 pt-4">
          <Skeleton className="h-4 w-full max-w-64" />
          <Skeleton className="h-4 w-full max-w-48" />
        </CardContent>
      </Card>
    </div>
  );
}

/**
 * Read-only Subscription Plan profile page ("Voir", Phase 10.4) — same
 * structure as `ClassDetailPage`: a back button, loading skeleton/
 * not-found/error/loaded branches driven by `useSubscriptionPlan`, an
 * icon header, then the "Informations de l'abonnement" section
 * (`SubscriptionPlanDetailCard`).
 */
export function SubscriptionPlanDetailPage() {
  const params = useParams<{ id: string }>();
  const planId = Number(params.id);
  const navigate = useNavigate();

  const { plan, loading, error, notFound, reload } = useSubscriptionPlan(planId);

  function handleBack() {
    navigate("/subscriptions/plans");
  }

  return (
    <div>
      <Button variant="ghost" size="sm" className="mb-3" onClick={handleBack}>
        <ArrowLeft className="size-4" />
        Retour aux formules d'abonnement
      </Button>

      {loading ? (
        <DetailPageSkeleton />
      ) : notFound ? (
        <div className="flex flex-col items-center gap-3">
          <EmptyState
            icon={CreditCard}
            title="Abonnement introuvable"
            description="Cet abonnement n'existe pas ou n'est plus disponible."
          />
          <Button variant="outline" size="sm" onClick={handleBack}>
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
        <div className="flex flex-col gap-5">
          <div className="flex items-center gap-4">
            <div className="flex size-16 items-center justify-center rounded-full bg-muted">
              <CreditCard className="size-6 text-muted-foreground" />
            </div>
            <div className="flex flex-col gap-1">
              <h2 className="text-lg font-semibold text-foreground">{plan.title}</h2>
            </div>
          </div>

          <SubscriptionPlanDetailCard plan={plan} />
        </div>
      ) : null}
    </div>
  );
}
