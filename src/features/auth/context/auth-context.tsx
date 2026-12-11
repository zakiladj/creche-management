import { createContext, useCallback, useContext, useEffect, useMemo, useState } from "react";

import { createFirstAdmin, getCurrentSession, isInitialized, login, logout } from "../api/auth-api";
import type { AuthenticatedUser, CreateFirstAdminInput, LoginInput } from "../types/auth";

/**
 * Three-state bootstrap, decided once on app mount by calling the
 * backend (never assumed/cached client-side): `"loading"` while that
 * check is in flight, `"setup"` when `is_initialized_command` returns
 * `false` (a fresh install with zero users — First Admin Setup),
 * `"ready"` once initialized, regardless of whether a session already
 * exists (`user` is then either the restored session or `null`,
 * deciding Login vs. the app shell).
 */
type BootstrapStatus = "loading" | "setup" | "ready";

interface AuthContextValue {
  status: BootstrapStatus;
  user: AuthenticatedUser | null;
  signIn: (input: LoginInput) => Promise<void>;
  completeFirstAdminSetup: (input: CreateFirstAdminInput) => Promise<void>;
  signOut: () => Promise<void>;
  /** Re-reads the live session from the backend — used after an Admin edits their own permissions mid-session, or to recover from a stale-session redirect. */
  refreshSession: () => Promise<void>;
}

const AuthContext = createContext<AuthContextValue | undefined>(undefined);

export function AuthProvider({ children }: { children: React.ReactNode }) {
  const [status, setStatus] = useState<BootstrapStatus>("loading");
  const [user, setUser] = useState<AuthenticatedUser | null>(null);

  useEffect(() => {
    let cancelled = false;

    async function bootstrap() {
      const initialized = await isInitialized();
      if (cancelled) return;
      if (!initialized) {
        setStatus("setup");
        return;
      }
      const session = await getCurrentSession();
      if (cancelled) return;
      setUser(session);
      setStatus("ready");
    }

    bootstrap().catch((error) => {
      console.error("[auth] failed to bootstrap the session:", error);
      if (!cancelled) setStatus("ready");
    });

    return () => {
      cancelled = true;
    };
  }, []);

  const signIn = useCallback(async (input: LoginInput) => {
    const session = await login(input);
    setUser(session);
  }, []);

  const completeFirstAdminSetup = useCallback(async (input: CreateFirstAdminInput) => {
    const session = await createFirstAdmin(input);
    setUser(session);
    setStatus("ready");
  }, []);

  const signOut = useCallback(async () => {
    await logout();
    setUser(null);
  }, []);

  const refreshSession = useCallback(async () => {
    const session = await getCurrentSession();
    setUser(session);
  }, []);

  const value = useMemo(
    () => ({ status, user, signIn, completeFirstAdminSetup, signOut, refreshSession }),
    [status, user, signIn, completeFirstAdminSetup, signOut, refreshSession],
  );

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}

export function useAuth(): AuthContextValue {
  const context = useContext(AuthContext);
  if (!context) {
    throw new Error("useAuth must be used within an AuthProvider");
  }
  return context;
}
