import type { ReactNode } from "react";
import { ShieldAlert } from "lucide-react";

import { useAuth } from "../context/auth-context";
import { canView } from "../lib/permissions";
import type { Module } from "../types/auth";

/**
 * Backend-independent, UI-only gate: this is what stops a hidden
 * route from rendering when a user types its URL directly — but it
 * is never the real security boundary (rule: "hiding UI is not
 * security"). Every command the resulting page calls re-checks the
 * exact same permission on the backend, independently.
 */
export function RouteGuard({ module, children }: { module: Module; children: ReactNode }) {
  const { user } = useAuth();

  if (!canView(user, module)) {
    return (
      <div className="flex flex-col items-center justify-center gap-2 px-6 py-16 text-center">
        <ShieldAlert className="size-6 text-destructive" />
        <p className="text-sm font-medium text-foreground">Accès refusé</p>
        <p className="text-sm text-muted-foreground">Vous n'avez pas l'autorisation d'accéder à cette section.</p>
      </div>
    );
  }

  return <>{children}</>;
}

/** Same principle, for the Admin-only Users section — never gated by a module permission at all. */
export function RequireAdmin({ children }: { children: ReactNode }) {
  const { user } = useAuth();

  if (user?.role !== "ADMIN") {
    return (
      <div className="flex flex-col items-center justify-center gap-2 px-6 py-16 text-center">
        <ShieldAlert className="size-6 text-destructive" />
        <p className="text-sm font-medium text-foreground">Accès refusé</p>
        <p className="text-sm text-muted-foreground">Vous n'avez pas l'autorisation d'accéder à cette section.</p>
      </div>
    );
  }

  return <>{children}</>;
}
