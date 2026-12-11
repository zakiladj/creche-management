import { useState } from "react";
import { KeyRound, Pencil, Power, ShieldCheck } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { EmptyState } from "@/components/empty-state";
import { useAuth } from "@/features/auth/context/auth-context";

import { useSetUserActive } from "../hooks/use-user-mutations";
import type { UserWithPermissions } from "../types/user";
import { EditPermissionsDialog } from "./edit-permissions-dialog";
import { EditUserProfileDialog } from "./edit-user-profile-dialog";
import { ResetPasswordDialog } from "./reset-password-dialog";

const ROLE_LABELS: Record<string, string> = { ADMIN: "Administrateur", ASSISTANT: "Assistante" };

interface UsersTableProps {
  users: UserWithPermissions[];
  onChanged: () => void;
}

/**
 * Icon convention (rule 61): `Pencil` means Edit, reused here for
 * "Modifier." `Power` is this table's own "Activer/Désactiver" toggle
 * — colored with the existing destructive/success convention (rule
 * 62): deactivating (a state-changing, cautionary action) uses the
 * `destructive` button variant, activating uses `outline`.
 */
export function UsersTable({ users, onChanged }: UsersTableProps) {
  const { user: currentUser } = useAuth();
  const { setUserActive, loading: togglingActive } = useSetUserActive();
  const [editingProfile, setEditingProfile] = useState<UserWithPermissions | null>(null);
  const [editingPermissions, setEditingPermissions] = useState<UserWithPermissions | null>(null);
  const [resettingPassword, setResettingPassword] = useState<UserWithPermissions | null>(null);
  const [toggleError, setToggleError] = useState<string | null>(null);

  async function handleToggleActive(target: UserWithPermissions) {
    setToggleError(null);
    try {
      await setUserActive(target.user.id, !target.user.is_active);
      onChanged();
    } catch (err) {
      const message = (err as { message?: string } | undefined)?.message ?? "Une erreur inattendue est survenue.";
      setToggleError(message);
    }
  }

  if (users.length === 0) {
    return <EmptyState title="Aucun utilisateur" description="Créez le premier compte à l'aide du bouton « Nouvel utilisateur »." />;
  }

  const activeAdminCount = users.filter((entry) => entry.user.role === "ADMIN" && entry.user.is_active).length;

  return (
    <div className="flex flex-col gap-2">
      {toggleError && <p className="text-sm text-destructive">{toggleError}</p>}
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead>Nom complet</TableHead>
            <TableHead>Nom d'utilisateur</TableHead>
            <TableHead>Rôle</TableHead>
            <TableHead>Statut</TableHead>
            <TableHead className="text-right">Actions</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {users.map((entry) => {
            const isSelf = currentUser?.id === entry.user.id;
            const isLastActiveAdmin = entry.user.role === "ADMIN" && entry.user.is_active && activeAdminCount <= 1;
            return (
              <TableRow key={entry.user.id}>
                <TableCell className="font-medium text-foreground">{entry.user.full_name}</TableCell>
                <TableCell className="text-muted-foreground">{entry.user.username}</TableCell>
                <TableCell>{ROLE_LABELS[entry.user.role]}</TableCell>
                <TableCell>
                  <Badge variant={entry.user.is_active ? "success" : "destructive"}>{entry.user.is_active ? "Actif" : "Inactif"}</Badge>
                </TableCell>
                <TableCell className="flex justify-end gap-1.5">
                  <Button variant="outline" size="icon-sm" aria-label="Modifier" onClick={() => setEditingProfile(entry)}>
                    <Pencil className="size-3.5" />
                  </Button>
                  {entry.user.role === "ASSISTANT" && (
                    <Button variant="outline" size="icon-sm" aria-label="Permissions" onClick={() => setEditingPermissions(entry)}>
                      <ShieldCheck className="size-3.5" />
                    </Button>
                  )}
                  <Button variant="outline" size="icon-sm" aria-label="Réinitialiser le mot de passe" onClick={() => setResettingPassword(entry)}>
                    <KeyRound className="size-3.5" />
                  </Button>
                  <Button
                    variant={entry.user.is_active ? "destructive" : "outline"}
                    size="icon-sm"
                    aria-label={entry.user.is_active ? "Désactiver" : "Activer"}
                    title={isLastActiveAdmin ? "Impossible de désactiver le dernier administrateur actif" : undefined}
                    disabled={togglingActive || isLastActiveAdmin || (isSelf && entry.user.is_active)}
                    onClick={() => void handleToggleActive(entry)}
                  >
                    <Power className="size-3.5" />
                  </Button>
                </TableCell>
              </TableRow>
            );
          })}
        </TableBody>
      </Table>

      {editingProfile && <EditUserProfileDialog user={editingProfile} open onOpenChange={(open) => !open && setEditingProfile(null)} onUpdated={onChanged} />}
      {editingPermissions && <EditPermissionsDialog user={editingPermissions} open onOpenChange={(open) => !open && setEditingPermissions(null)} onUpdated={onChanged} />}
      {resettingPassword && <ResetPasswordDialog user={resettingPassword} open onOpenChange={(open) => !open && setResettingPassword(null)} onReset={onChanged} />}
    </div>
  );
}
