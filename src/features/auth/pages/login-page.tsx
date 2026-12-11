import { useState, type FormEvent } from "react";
import { LogIn } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

import { useAuth } from "../context/auth-context";
import { toAuthErrorMessage } from "../lib/auth-errors";

/**
 * A small, 2-field form — deliberately plain `useState`, not React
 * Hook Form + Zod (rule 48 governs business-entity forms; this is
 * session bootstrapping with no client-side validation worth doing,
 * since the backend never reveals which half of the credentials was
 * wrong anyway).
 */
export function LoginPage() {
  const { signIn } = useAuth();
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    if (submitting) return;

    setSubmitting(true);
    setError(null);
    try {
      await signIn({ username, password });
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
            <LogIn className="size-5" />
          </div>
          <CardTitle>Connexion</CardTitle>
        </CardHeader>
        <CardContent>
          <form className="flex flex-col gap-4" onSubmit={handleSubmit}>
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="login-username">Nom d'utilisateur</Label>
              <Input id="login-username" autoFocus value={username} onChange={(event) => setUsername(event.target.value)} disabled={submitting} />
            </div>
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="login-password">Mot de passe</Label>
              <Input id="login-password" type="password" value={password} onChange={(event) => setPassword(event.target.value)} disabled={submitting} />
            </div>

            {error && <p className="text-sm text-destructive">{error}</p>}

            <Button type="submit" disabled={submitting || !username || !password} className="mt-1">
              Se connecter
            </Button>
          </form>
        </CardContent>
      </Card>
    </div>
  );
}
