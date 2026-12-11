import { Banknote, BarChart3, CalendarCheck, Landmark, Receipt, UserPlus, Zap, type LucideIcon } from "lucide-react";
import { Link } from "react-router";

import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { useAuth } from "@/features/auth/context/auth-context";
import { canManage, canView } from "@/features/auth/lib/permissions";
import type { Module } from "@/features/auth/types/auth";

interface QuickAction {
  to: string;
  label: string;
  icon: LucideIcon;
  accent: string;
  module: Module;
  /** `manage` for actions that create something, `view` for read-only destinations. */
  need: "manage" | "view";
}

/** Every destination is an existing route (see `App.tsx`). */
const ACTIONS: QuickAction[] = [
  { to: "/children/new", label: "Ajouter un enfant", icon: UserPlus, accent: "blue", module: "CHILDREN", need: "manage" },
  { to: "/attendance", label: "Marquer les présences", icon: CalendarCheck, accent: "teal", module: "ATTENDANCE", need: "manage" },
  { to: "/finance/transactions", label: "Enregistrer un paiement", icon: Banknote, accent: "green", module: "FINANCE", need: "manage" },
  { to: "/finance/expenses", label: "Ajouter une charge", icon: Receipt, accent: "amber", module: "FINANCE", need: "manage" },
  { to: "/finance/cash", label: "Gérer la caisse", icon: Landmark, accent: "cyan", module: "FINANCE", need: "manage" },
  { to: "/reports", label: "Voir les rapports", icon: BarChart3, accent: "violet", module: "REPORTS", need: "view" },
];

/** Only the actions the signed-in user is actually allowed to use are shown. */
export function QuickActions() {
  const { user } = useAuth();
  const allowed = ACTIONS.filter((a) => (a.need === "manage" ? canManage(user, a.module) : canView(user, a.module)));
  if (allowed.length === 0) return null;
  return (
    <Card size="sm">
      <CardHeader>
        <CardTitle className="flex items-center gap-2">
          <Zap className="size-4 text-muted-foreground" aria-hidden />
          Actions rapides
        </CardTitle>
      </CardHeader>
      <CardContent>
        <ul className="grid grid-cols-2 gap-2 xl:grid-cols-3">
          {allowed.map((action) => (
            <li key={action.to}>
              <Link to={action.to} data-accent={action.accent} className="dash-interactive flex h-full items-center gap-2 rounded-lg border p-2 text-sm font-medium text-foreground">
                <span className="dash-accent-icon flex size-7 shrink-0 items-center justify-center rounded-md"><action.icon className="size-4" aria-hidden /></span>
                <span className="leading-tight">{action.label}</span>
              </Link>
            </li>
          ))}
        </ul>
      </CardContent>
    </Card>
  );
}
