import { useCallback, useState } from "react";

import { createUser, resetUserPassword, setUserActive, updateUserPermissions, updateUserProfile } from "../api/users-api";
import type { CreateUserInput, ModulePermissionInput, ResetPasswordInput, UpdateUserProfileInput, UserApiError, UserWithPermissions } from "../types/user";

/**
 * Five small mutation hooks, all for the one User Management page —
 * deliberately kept in a single file (rather than one file each, the
 * usual per-hook convention) given how small and tightly related they
 * are; each still follows the exact same local
 * `loading`/`error`/`success` shape every other mutation hook in this
 * project uses (e.g. `useCreateEmployee`).
 */

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<UserApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

interface MutationResult<Args extends unknown[], Result> {
  run: (...args: Args) => Promise<Result>;
  loading: boolean;
  error: string | null;
}

function useMutation<Args extends unknown[], Result>(label: string, request: (...args: Args) => Promise<Result>): MutationResult<Args, Result> {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const run = useCallback(
    async (...args: Args) => {
      setLoading(true);
      setError(null);
      try {
        const result = await request(...args);
        setLoading(false);
        return result;
      } catch (err: unknown) {
        console.error(`[users] ${label} failed:`, err);
        setError(toErrorMessage(err));
        setLoading(false);
        throw err;
      }
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [],
  );

  return { run, loading, error };
}

export function useCreateUser() {
  const { run, loading, error } = useMutation<[CreateUserInput], UserWithPermissions>("create_user_command", createUser);
  return { createUser: run, loading, error };
}

export function useUpdateUserProfile() {
  const { run, loading, error } = useMutation<[number, UpdateUserProfileInput], UserWithPermissions>("update_user_profile_command", updateUserProfile);
  return { updateUserProfile: run, loading, error };
}

export function useSetUserActive() {
  const { run, loading, error } = useMutation<[number, boolean], UserWithPermissions>("set_user_active_command", setUserActive);
  return { setUserActive: run, loading, error };
}

export function useResetUserPassword() {
  const { run, loading, error } = useMutation<[number, ResetPasswordInput], void>("reset_user_password_command", resetUserPassword);
  return { resetUserPassword: run, loading, error };
}

export function useUpdateUserPermissions() {
  const { run, loading, error } = useMutation<[number, ModulePermissionInput[]], UserWithPermissions>("update_user_permissions_command", updateUserPermissions);
  return { updateUserPermissions: run, loading, error };
}
