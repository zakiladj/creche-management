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

import { useUpdateUserProfile } from "../hooks/use-user-mutations";
import type { UserWithPermissions } from "../types/user";

interface EditUserProfileDialogProps {
  user: UserWithPermissions;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onUpdated: () => void;
}

/** Full name/username only — role is permanent after creation (see `user_service.rs`'s own doc comment on why no "change role" command exists), and password changes go through `ResetPasswordDialog` instead. */
export function EditUserProfileDialog({ user, open, onOpenChange, onUpdated }: EditUserProfileDialogProps) {
  const { updateUserProfile, loading, error } = useUpdateUserProfile();
  const [fullName, setFullName] = useState(user.user.full_name);
  const [username, setUsername] = useState(user.user.username);

  useEffect(() => {
    if (open) {
      setFullName(user.user.full_name);
      setUsername(user.user.username);
    }
  }, [open, user.user.full_name, user.user.username]);

  async function handleSubmit() {
    try {
      await updateUserProfile(user.user.id, { full_name: fullName, username });
      onOpenChange(false);
      onUpdated();
    } catch {
      // `error` already carries the French message.
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Modifier l'utilisateur</DialogTitle>
          <DialogDescription>Le rôle et le mot de passe se modifient séparément.</DialogDescription>
        </DialogHeader>

        <div className="flex flex-col gap-4">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="edit-user-full-name">Nom complet</Label>
            <Input id="edit-user-full-name" value={fullName} onChange={(event) => setFullName(event.target.value)} disabled={loading} />
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="edit-user-username">Nom d'utilisateur</Label>
            <Input id="edit-user-username" value={username} onChange={(event) => setUsername(event.target.value)} disabled={loading} />
          </div>
          {error && <p className="text-sm text-destructive">{error}</p>}
        </div>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)} disabled={loading}>
            Annuler
          </Button>
          <Button onClick={() => void handleSubmit()} disabled={loading || !fullName || !username}>
            {loading && <Loader2 className="size-3.5 animate-spin" />}
            Enregistrer
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
