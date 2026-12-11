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
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import type { ModulePermission, UserRole } from "@/features/auth/types/auth";

import { getDefaultAssistantPermissions } from "../api/users-api";
import { useCreateUser } from "../hooks/use-user-mutations";
import { PermissionMatrix } from "./permission-matrix";

const ROLE_LABELS: Record<UserRole, string> = { ADMIN: "Administrateur", ASSISTANT: "Assistante" };

interface CreateUserDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onCreated: () => void;
}

/**
 * Selecting `ASSISTANT` pre-fills the matrix from the backend's own
 * canonical defaults (`get_default_assistant_permissions_command` —
 * the single source, rule: never duplicate default values in the
 * frontend); the Admin may still edit every row before saving.
 * Selecting `ADMIN` shows "Accès complet" instead — there is no
 * editable matrix for an Admin at all.
 */
export function CreateUserDialog({ open, onOpenChange, onCreated }: CreateUserDialogProps) {
  const { createUser, loading, error } = useCreateUser();
  const [fullName, setFullName] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [role, setRole] = useState<UserRole>("ASSISTANT");
  const [permissions, setPermissions] = useState<ModulePermission[]>([]);

  useEffect(() => {
    if (!open) return;
    setFullName("");
    setUsername("");
    setPassword("");
    setConfirmPassword("");
    setRole("ASSISTANT");
    getDefaultAssistantPermissions()
      .then(setPermissions)
      .catch((err: unknown) => console.error("[users] get_default_assistant_permissions_command failed:", err));
  }, [open]);

  async function handleSubmit() {
    try {
      await createUser({
        full_name: fullName,
        username,
        password,
        confirm_password: confirmPassword,
        role,
        permissions: role === "ASSISTANT" ? permissions.map(({ module, can_view, can_manage }) => ({ module, can_view, can_manage })) : null,
      });
      onOpenChange(false);
      onCreated();
    } catch {
      // `error` from the hook already carries the French message; nothing further to do.
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-w-lg">
        <DialogHeader>
          <DialogTitle>Nouvel utilisateur</DialogTitle>
          <DialogDescription>Créez un compte administrateur ou assistante.</DialogDescription>
        </DialogHeader>

        <div className="flex flex-col gap-4">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="create-user-full-name">Nom complet</Label>
            <Input id="create-user-full-name" value={fullName} onChange={(event) => setFullName(event.target.value)} disabled={loading} />
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="create-user-username">Nom d'utilisateur</Label>
            <Input id="create-user-username" value={username} onChange={(event) => setUsername(event.target.value)} disabled={loading} />
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="create-user-role">Rôle</Label>
            <Select value={role} onValueChange={(value) => setRole(value as UserRole)}>
              <SelectTrigger id="create-user-role" className="w-full">
                <SelectValue>{(value: UserRole) => ROLE_LABELS[value]}</SelectValue>
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="ADMIN">Administrateur</SelectItem>
                <SelectItem value="ASSISTANT">Assistante</SelectItem>
              </SelectContent>
            </Select>
          </div>
          <div className="grid grid-cols-2 gap-4">
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="create-user-password">Mot de passe</Label>
              <Input id="create-user-password" type="password" value={password} onChange={(event) => setPassword(event.target.value)} disabled={loading} />
            </div>
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="create-user-confirm-password">Confirmer le mot de passe</Label>
              <Input id="create-user-confirm-password" type="password" value={confirmPassword} onChange={(event) => setConfirmPassword(event.target.value)} disabled={loading} />
            </div>
          </div>

          {role === "ADMIN" ? (
            <p className="rounded-md bg-muted/40 px-3 py-2 text-sm text-muted-foreground">Accès complet — un administrateur a toujours accès à l'ensemble des modules.</p>
          ) : (
            <PermissionMatrix permissions={permissions} onChange={setPermissions} disabled={loading} />
          )}

          {error && <p className="text-sm text-destructive">{error}</p>}
        </div>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)} disabled={loading}>
            Annuler
          </Button>
          <Button onClick={() => void handleSubmit()} disabled={loading || !fullName || !username || !password || !confirmPassword}>
            {loading && <Loader2 className="size-3.5 animate-spin" />}
            Créer
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
