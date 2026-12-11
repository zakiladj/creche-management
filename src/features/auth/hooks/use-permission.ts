import { useAuth } from "../context/auth-context";
import { canManage, canView } from "../lib/permissions";
import type { Module } from "../types/auth";

/**
 * The one hook every feature page uses to decide whether to show its
 * own "Ajouter"/"Modifier"/"Supprimer" actions — e.g.
 * `const { manage } = usePermission("CHILDREN"); {manage && <Button>Ajouter</Button>}`.
 * Purely a display decision: the backend's own `require_manage`
 * re-checks independently on every mutating command, so hiding a
 * button here is UX, not the security boundary.
 */
export function usePermission(module: Module): { view: boolean; manage: boolean } {
  const { user } = useAuth();
  return { view: canView(user, module), manage: canManage(user, module) };
}
