import { useEffect, useState } from "react";
import { Loader2 } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { ModulePermission } from "@/features/auth/types/auth";

import { useUpdateUserPermissions } from "../hooks/use-user-mutations";
import type { UserWithPermissions } from "../types/user";
import { PermissionMatrix } from "./permission-matrix";

interface EditPermissionsDialogProps {
  user: UserWithPermissions;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onUpdated: () => void;
}

/** Reopening this later always starts from the Assistant's own current, already-saved matrix (never the defaults again) — defaults are a creation-time starting point only. */
export function EditPermissionsDialog({ user, open, onOpenChange, onUpdated }: EditPermissionsDialogProps) {
  const { updateUserPermissions, loading, error } = useUpdateUserPermissions();
  const [permissions, setPermissions] = useState<ModulePermission[]>(user.permissions);

  useEffect(() => {
    if (open) setPermissions(user.permissions);
  }, [open, user.permissions]);

  async function handleSubmit() {
    try {
      await updateUserPermissions(
        user.user.id,
        permissions.map(({ module, can_view, can_manage }) => ({ module, can_view, can_manage })),
      );
      onOpenChange(false);
      onUpdated();
    } catch {
      // `error` already carries the French message.
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-w-lg">
        <DialogHeader>
          <DialogTitle>Permissions de {user.user.full_name}</DialogTitle>
          <DialogDescription>Cochez « Gérer » pour autoriser la création/modification ; « Voir » s'active automatiquement.</DialogDescription>
        </DialogHeader>

        <PermissionMatrix permissions={permissions} onChange={setPermissions} disabled={loading} />

        {error && <p className="text-sm text-destructive">{error}</p>}

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)} disabled={loading}>
            Annuler
          </Button>
          <Button onClick={() => void handleSubmit()} disabled={loading}>
            {loading && <Loader2 className="size-3.5 animate-spin" />}
            Enregistrer
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
