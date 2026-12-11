import { useState } from "react";
import { Plus } from "lucide-react";

import { Button } from "@/components/ui/button";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { PageHeader } from "@/components/page-header";
import { Skeleton } from "@/components/ui/skeleton";

import { CreateUserDialog } from "../components/create-user-dialog";
import { UsersTable } from "../components/users-table";
import { useUsers } from "../hooks/use-users";

/** Admin-only (gated by `RequireAdmin` at the route level in `App.tsx`) — lists every user, with create/edit/permissions/reset-password/activate actions. */
export function UsersPage() {
  const { data, loading, error, reload } = useUsers();
  const [createOpen, setCreateOpen] = useState(false);

  return (
    <div>
      <div className="mb-5 flex flex-wrap items-start justify-between gap-3">
        <PageHeader title="Utilisateurs" subtitle="Gérez les comptes administrateurs et assistantes." />

        <Button variant="default" onClick={() => setCreateOpen(true)}>
          <Plus className="size-4" />
          Nouvel utilisateur
        </Button>
      </div>

      {loading && (
        <div className="flex flex-col gap-2">
          <Skeleton className="h-10 w-full" />
          <Skeleton className="h-10 w-full" />
          <Skeleton className="h-10 w-full" />
        </div>
      )}

      {!loading && error && <ErrorState title="Impossible de charger les utilisateurs." description={error} onRetry={reload} />}

      {!loading && !error && data && (data.length === 0 ? (
        <EmptyState title="Aucun utilisateur" description="Créez le premier compte à l'aide du bouton « Nouvel utilisateur »." />
      ) : (
        <UsersTable users={data} onChanged={reload} />
      ))}

      <CreateUserDialog open={createOpen} onOpenChange={setCreateOpen} onCreated={reload} />
    </div>
  );
}
