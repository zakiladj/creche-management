import type { LucideIcon } from "lucide-react";
import { Lock, TrendingDown, TrendingUp } from "lucide-react";
import { Link } from "react-router";

import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import type { WidgetStatus } from "../hooks/use-dashboard-widget";

export interface KpiCardProps {
  label: string;
  icon: LucideIcon;
  accent: "blue" | "teal" | "violet" | "cyan" | "amber" | "green";
  status: WidgetStatus;
  value: string;
  /** Secondary line under the value. */
  detail?: string;
  trend?: "up" | "down" | "flat";
  /** Existing route the card opens; omitted when the user cannot open it. */
  to?: string;
  index: number;
}

export function KpiCard({ label, icon: Icon, accent, status, value, detail, trend, to, index }: KpiCardProps) {
  const body = (
    <CardContent className="flex items-center gap-3">
      <div className="dash-accent-icon flex size-10 shrink-0 items-center justify-center rounded-lg">
        <Icon className="size-5" aria-hidden />
      </div>
      <div className="flex min-w-0 flex-col">
        <span className="truncate text-xs text-muted-foreground">{label}</span>
        {status === "loading" ? (
          <Skeleton className="mt-1 h-6 w-16" />
        ) : status === "ready" ? (
          <span className="text-2xl font-semibold leading-tight tabular-nums text-foreground">{value}</span>
        ) : status === "restricted" ? (
          <span className="flex items-center gap-1 text-sm text-muted-foreground">
            <Lock className="size-3.5" aria-hidden /> Accès restreint
          </span>
        ) : (
          <span className="text-sm text-muted-foreground">Indisponible</span>
        )}
        {status === "ready" && detail && (
          <span className="flex items-center gap-1 truncate text-xs text-muted-foreground">
            {trend === "up" && <TrendingUp className="size-3 text-(--dash-green)" aria-hidden />}
            {trend === "down" && <TrendingDown className="size-3 text-(--dash-red)" aria-hidden />}
            {detail}
          </span>
        )}
      </div>
    </CardContent>
  );

  const clickable = to && status === "ready";
  return (
    <Card
      size="sm"
      data-accent={accent}
      className="dash-rise"
      style={{ animationDelay: `${index * 30}ms` }}
      aria-label={status === "ready" ? `${label} : ${value}` : label}
    >
      {clickable ? (
        <Link to={to} className="dash-interactive block rounded-xl" aria-label={`${label} : ${value}. Ouvrir`}>
          {body}
        </Link>
      ) : (
        body
      )}
    </Card>
  );
}
