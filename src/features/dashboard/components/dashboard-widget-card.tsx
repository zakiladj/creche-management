import type { LucideIcon } from "lucide-react";
import { Lock, RefreshCw } from "lucide-react";
import type { ReactNode } from "react";

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { ErrorState } from "@/components/error-state";
import type { WidgetStatus } from "../hooks/use-dashboard-widget";

interface DashboardWidgetCardProps {
  title: string;
  icon?: LucideIcon;
  accent?: string;
  status: WidgetStatus;
  /** Message shown when the user lacks the permission for this widget. */
  restrictedMessage?: string;
  onRetry?: () => void;
  /** Controls placed in the header (period selector, "Voir tout"…). */
  action?: ReactNode;
  /** Skeleton height in px while loading. */
  skeletonHeight?: number;
  className?: string;
  children: ReactNode;
}

/**
 * The one shell every dashboard widget uses, so loading / error /
 * restricted states look and behave identically and one widget failing
 * never affects its neighbours.
 */
export function DashboardWidgetCard({
  title,
  icon: Icon,
  accent,
  status,
  restrictedMessage = "Votre compte n'a pas accès à cette section.",
  onRetry,
  action,
  skeletonHeight = 160,
  className,
  children,
}: DashboardWidgetCardProps) {
  return (
    <Card size="sm" className={className} data-accent={accent} aria-busy={status === "loading"}>
      <CardHeader className="flex-row items-center justify-between gap-2">
        <CardTitle className="flex items-center gap-2">
          {Icon && <Icon className="dash-accent-text size-4" aria-hidden />}
          {title}
        </CardTitle>
        {status === "ready" && action}
      </CardHeader>
      <CardContent className="min-h-0 flex-1">
        {status === "loading" ? (
          <Skeleton style={{ height: skeletonHeight }} />
        ) : status === "error" ? (
          <ErrorState title="Données indisponibles" description="Cette section n'a pas pu être chargée." onRetry={onRetry} />
        ) : status === "restricted" ? (
          <div className="flex flex-col items-center justify-center gap-2 px-4 py-8 text-center">
            <Lock className="size-5 text-muted-foreground" aria-hidden />
            <p className="text-sm text-muted-foreground">{restrictedMessage}</p>
          </div>
        ) : (
          children
        )}
      </CardContent>
    </Card>
  );
}

export function RefreshButton({ onClick, refreshing }: { onClick: () => void; refreshing: boolean }) {
  return (
    <Button variant="outline" size="sm" onClick={onClick} disabled={refreshing} aria-label="Actualiser le tableau de bord">
      <RefreshCw className={refreshing ? "dash-spin" : undefined} />
      Actualiser
    </Button>
  );
}
