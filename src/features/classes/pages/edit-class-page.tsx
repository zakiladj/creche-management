import { useState } from "react";
import { useNavigate, useParams } from "react-router";
import { ArrowLeft, School } from "lucide-react";
import { toast } from "sonner";

import { PageHeader } from "@/components/page-header";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";

import { ClassForm } from "../components/class-form";
import { useClass } from "../hooks/use-class";
import { useUpdateClass } from "../hooks/use-update-class";
import { toClassFormValues, toClassMutationInput } from "../lib/class-form-mapper";
import type { ClassFormValues } from "../schemas/class-schema";
import type { ClassApiError } from "../types/class";

function EditPageSkeleton() {
  return (
    <div className="flex max-w-3xl flex-col gap-5">
      <Card>
        <CardContent className="flex flex-col gap-3 pt-4">
          <Skeleton className="h-4 w-40" />
          <Skeleton className="h-8 w-full" />
        </CardContent>
      </Card>
    </div>
  );
}

/**
 * Edit page for a class (Phase 10.2) — same shape as
 * `EditEmployeePage`: loads the entity (`useClass`), pre-fills the
 * shared `ClassForm` via `defaultValues` (rule 50 — the same component
 * `NewClassPage` already uses, never forked) and calls `useUpdateClass`
 * on submit (`Page → Component → Hook → API`, no direct `invoke()`
 * here).
 *
 * `id`/`created_at`/`updated_at`/`created_by`/`updated_by` are never
 * rendered as editable inputs — `update_class_command` has no
 * parameter for any of them, so there is no code path through which
 * this page could send a different value.
 */
export function EditClassPage() {
  const params = useParams<{ id: string }>();
  const classId = Number(params.id);
  const navigate = useNavigate();

  const { classItem, loading, error, notFound, reload } = useClass(classId);
  const { updateClass } = useUpdateClass();
  const [submitting, setSubmitting] = useState(false);

  function handleBackToList() {
    navigate("/groups");
  }

  function handleBackToProfile() {
    navigate(`/groups/${classId}`);
  }

  async function handleSubmit(values: ClassFormValues) {
    if (submitting) return; // guards against a double Enter/click before state settles
    setSubmitting(true);

    try {
      await updateClass(classId, toClassMutationInput(values));

      toast.success("Informations de la classe mises à jour avec succès.");
      // Never splice the update into local state by hand: navigating to
      // `/groups/:id` remounts `ClassDetailPage`, whose own `useClass`
      // re-fetches — same rule-54 convention `EditEmployeePage` already
      // follows.
      navigate(`/groups/${classId}`);
    } catch (err) {
      // Technical detail is logged for developers only; the toast shown
      // to the user stays a clean, French message — the backend's own
      // Validation message when there is one, otherwise a generic
      // fallback (never a raw Rust/SQLite error) — same convention as
      // `EditEmployeePage`.
      console.error("[classes] update_class_command failed:", err);
      const apiError = err as Partial<ClassApiError> | undefined;
      if (apiError?.kind === "Validation" && apiError.message) {
        toast.error(apiError.message);
      } else {
        toast.error("Impossible de mettre à jour les informations de la classe.");
      }
      setSubmitting(false);
    }
  }

  return (
    <div>
      <Button variant="ghost" size="sm" className="mb-3" onClick={handleBackToProfile}>
        <ArrowLeft className="size-4" />
        Retour à la fiche
      </Button>

      {loading ? (
        <EditPageSkeleton />
      ) : notFound ? (
        <div className="flex flex-col items-center gap-3">
          <EmptyState
            icon={School}
            title="Classe introuvable"
            description="Cette classe n'existe pas ou n'est plus disponible."
          />
          <Button variant="outline" size="sm" onClick={handleBackToList}>
            Retour aux classes
          </Button>
        </div>
      ) : error ? (
        <ErrorState
          title="Impossible de charger la fiche de la classe."
          description={error}
          onRetry={reload}
        />
      ) : classItem ? (
        <>
          <PageHeader
            title="Modifier la classe"
            subtitle="Mettez à jour les informations de la classe."
          />
          <div className="max-w-3xl">
            <ClassForm
              onSubmit={handleSubmit}
              onCancel={handleBackToProfile}
              submitting={submitting}
              defaultValues={toClassFormValues(classItem)}
            />
          </div>
        </>
      ) : null}
    </div>
  );
}
