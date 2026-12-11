import { useState, type FormEvent } from "react";
import { ShieldCheck } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

import { useAuth } from "../context/auth-context";
import { toAuthErrorMessage } from "../lib/auth-errors";

/** Shown only once, on a fresh installation with zero users — `AuthProvider`'s own bootstrap check decides this, never a route the user can navigate back to afterward. */
export function FirstAdminSetupPage() {
  const { completeFirstAdminSetup } = useAuth();
  const [fullName, setFullName] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    if (submitting) return;

    setSubmitting(true);
    setError(null);
    try {
      await completeFirstAdminSetup({ full_name: fullName, username, password, confirm_password: confirmPassword });
    } catch (caught) {
      setError(toAuthErrorMessage(caught));
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="flex h-screen w-screen items-center justify-center bg-background p-4">
      <Card className="w-full max-w-sm">
        <CardHeader className="items-center gap-2 text-center">
          <div className="flex size-10 items-center justify-center rounded-md bg-primary/10 text-primary">
            <ShieldCheck className="size-5" />
          </div>
          <CardTitle>Création du compte administrateur</CardTitle>
        </CardHeader>
        <CardContent>
          <form className="flex flex-col gap-4" onSubmit={handleSubmit}>
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="setup-full-name">Nom complet</Label>
              <Input id="setup-full-name" autoFocus value={fullName} onChange={(event) => setFullName(event.target.value)} disabled={submitting} />
            </div>
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="setup-username">Nom d'utilisateur</Label>
              <Input id="setup-username" value={username} onChange={(event) => setUsername(event.target.value)} disabled={submitting} />
            </div>
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="setup-password">Mot de passe</Label>
              <Input id="setup-password" type="password" value={password} onChange={(event) => setPassword(event.target.value)} disabled={submitting} />
            </div>
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="setup-confirm-password">Confirmer le mot de passe</Label>
              <Input id="setup-confirm-password" type="password" value={confirmPassword} onChange={(event) => setConfirmPassword(event.target.value)} disabled={submitting} />
            </div>

            {error && <p className="text-sm text-destructive">{error}</p>}

            <Button type="submit" disabled={submitting || !fullName || !username || !password || !confirmPassword} className="mt-1">
              Créer le compte
            </Button>
          </form>
        </CardContent>
      </Card>
    </div>
  );
}
