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

import { useResetUserPassword } from "../hooks/use-user-mutations";
import type { UserWithPermissions } from "../types/user";

interface ResetPasswordDialogProps {
  user: UserWithPermissions;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onReset: () => void;
}

/** Never shows or asks for the old password — there is no code path that could reveal it, only a fresh Argon2id hash is ever stored. */
export function ResetPasswordDialog({ user, open, onOpenChange, onReset }: ResetPasswordDialogProps) {
  const { resetUserPassword, loading, error } = useResetUserPassword();
  const [newPassword, setNewPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");

  useEffect(() => {
    if (open) {
      setNewPassword("");
      setConfirmPassword("");
    }
  }, [open]);

  async function handleSubmit() {
    try {
      await resetUserPassword(user.user.id, { new_password: newPassword, confirm_password: confirmPassword });
      onOpenChange(false);
      onReset();
    } catch {
      // `error` already carries the French message.
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Réinitialiser le mot de passe</DialogTitle>
          <DialogDescription>Définissez un nouveau mot de passe pour {user.user.full_name}.</DialogDescription>
        </DialogHeader>

        <div className="flex flex-col gap-4">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="reset-password-new">Nouveau mot de passe</Label>
            <Input id="reset-password-new" type="password" value={newPassword} onChange={(event) => setNewPassword(event.target.value)} disabled={loading} />
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="reset-password-confirm">Confirmer le mot de passe</Label>
            <Input id="reset-password-confirm" type="password" value={confirmPassword} onChange={(event) => setConfirmPassword(event.target.value)} disabled={loading} />
          </div>
          {error && <p className="text-sm text-destructive">{error}</p>}
        </div>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)} disabled={loading}>
            Annuler
          </Button>
          <Button onClick={() => void handleSubmit()} disabled={loading || !newPassword || !confirmPassword}>
            {loading && <Loader2 className="size-3.5 animate-spin" />}
            Réinitialiser
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
