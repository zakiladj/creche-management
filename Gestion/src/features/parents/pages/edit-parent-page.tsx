import { useState } from "react";
import { useNavigate, useParams } from "react-router";
import { ArrowLeft, User } from "lucide-react";
import { toast } from "sonner";

import { PageHeader } from "@/components/page-header";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";

import { ParentForm } from "../components/parent-form";
import { useCreateParentDocument } from "../hooks/use-create-parent-document";
import { useParent } from "../hooks/use-parent";
import { useUpdateParent } from "../hooks/use-update-parent";
import { toParentFormValues, toParentMutationInput } from "../lib/parent-form-mapper";
import type { ParentFormValues } from "../schemas/parent-schema";
import type { ParentApiError } from "../types/parent";

function EditPageSkeleton() {
  return (
    <div className="flex max-w-3xl flex-col gap-5">
      {Array.from({ length: 2 }, (_, index) => (
        <Card key={index}>
          <CardContent className="flex flex-col gap-3 pt-4">
            <Skeleton className="h-4 w-40" />
            <Skeleton className="h-8 w-full" />
          </CardContent>
        </Card>
      ))}
    </div>
  );
}

/**
 * Edit page for a parent (Step 9.8) — same shape as `EditChildPage`:
 * loads the entity (`useParent`), pre-fills the shared `ParentForm` via
 * `defaultValues` (rule 50/63 — the same form component Create already
 * uses, never forked) and calls `useUpdateParent` on submit
 * (`Page → Component → Hook → API`, no direct `invoke()` here). Optional
 * identity/authorization document replacement reuses the existing
 * `useCreateParentDocument` (Step 9.6.6) the same non-blocking way
 * `EditChildPage` attaches a replacement photo/certificate: the base
 * update must succeed first, then each document is attached
 * independently, and neither failing undoes the already-successful
 * update.
 *
 * `id`/`created_at`/`updated_at` are never rendered as editable inputs —
 * `update_parent_command` has no parameter for any of them, so there is
 * no code path through which this page could send a different value
 * (same guarantee `EditChildPage` already relies on for
 * `registration_number`). Child-parent relationships are entirely out
 * of scope here: they are managed from the Child Profile
 * (`ReplaceParentDialog`/`DissociateParentDialog`, Step 9.7.3), not from
 * this page, and nothing here reads or writes `child_parents`.
 */
export function EditParentPage() {
  const params = useParams<{ id: string }>();
  const parentId = Number(params.id);
  const navigate = useNavigate();

  const { parent, loading, error, notFound, reload } = useParent(parentId);
  const { updateParent } = useUpdateParent();
  const { createParentDocument } = useCreateParentDocument();
  const [submitting, setSubmitting] = useState(false);

  function handleBackToList() {
    navigate("/parents");
  }

  function handleBackToProfile() {
    navigate(`/parents/${parentId}`);
  }

  async function handleSubmit(
    values: ParentFormValues,
    identityDocumentPath: string | null,
    authorizationDocumentPath: string | null,
  ) {
    if (submitting) return; // guards against a double Enter/click before state settles
    setSubmitting(true);

    try {
      await updateParent(parentId, toParentMutationInput(values));

      // The base update already succeeded, so each optional document
      // replacement is attached independently afterward — one failing
      // never blocks the other or undoes the already-successful update.
      // Same pattern as `EditChildPage`'s photo/certificate replacement.
      if (identityDocumentPath) {
        try {
          await createParentDocument({
            parent_id: parentId,
            document_type: "identity",
            source_path: identityDocumentPath,
          });
        } catch (docError) {
          console.error("[parents] create_parent_document_command (identity) failed:", docError);
          toast.warning("Les informations ont été mises à jour, mais la pièce d'identité n'a pas pu être ajoutée.");
        }
      }

      if (authorizationDocumentPath) {
        try {
          await createParentDocument({
            parent_id: parentId,
            document_type: "authorization",
            source_path: authorizationDocumentPath,
          });
        } catch (docError) {
          console.error("[parents] create_parent_document_command (authorization) failed:", docError);
          toast.warning("Les informations ont été mises à jour, mais l'autorisation n'a pas pu être ajoutée.");
        }
      }

      toast.success("Informations du parent mises à jour avec succès.");
      // Never splice the update into local state by hand: navigating to
      // `/parents/:id` remounts `ParentDetailPage`, whose own `useParent`
      // re-fetches from `get_parent_by_id_command` — same rule-54
      // convention `EditChildPage` already follows.
      navigate(`/parents/${parentId}`);
    } catch (err) {
      // Technical detail is logged for developers only; the toast shown
      // to the user stays a clean, French message — the backend's own
      // Validation message when there is one, otherwise a generic
      // fallback (never a raw Rust/SQLite error) — same convention as
      // `EditChildPage`.
      console.error("[parents] update_parent_command failed:", err);
      const apiError = err as Partial<ParentApiError> | undefined;
      if (apiError?.kind === "Validation" && apiError.message) {
        toast.error(apiError.message);
      } else {
        toast.error("Impossible de mettre à jour les informations du parent.");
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
            icon={User}
            title="Parent introuvable"
            description="Ce parent n'existe pas ou n'est plus disponible."
          />
          <Button variant="outline" size="sm" onClick={handleBackToList}>
            Retour aux parents
          </Button>
        </div>
      ) : error ? (
        <ErrorState
          title="Impossible de charger la fiche du parent."
          description={error}
          onRetry={reload}
        />
      ) : parent ? (
        <>
          <PageHeader
            title="Modifier le parent"
            subtitle="Mettez à jour les informations du parent."
          />
          <div className="max-w-3xl">
            <ParentForm
              onSubmit={handleSubmit}
              onCancel={handleBackToProfile}
              submitting={submitting}
              defaultValues={toParentFormValues(parent)}
            />
          </div>
        </>
      ) : null}
    </div>
  );
}
