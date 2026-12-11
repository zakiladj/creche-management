import { useNavigate, useSearchParams } from "react-router";
import { ArrowLeft } from "lucide-react";
import { toast } from "sonner";

import { PageHeader } from "@/components/page-header";
import { Button } from "@/components/ui/button";

import { ParentForm } from "../components/parent-form";
import { useAddParentToChild } from "../hooks/use-add-parent-to-child";
import { useCreateParent } from "../hooks/use-create-parent";
import { useCreateParentDocument } from "../hooks/use-create-parent-document";
import type { ParentFormValues } from "../schemas/parent-schema";
import type { ParentApiError } from "../types/parent";

const RELATION_TITLES_FR: Record<string, string> = {
  Father: "Ajouter le père",
  Mother: "Ajouter la mère",
};

const RELATION_LINK_PHRASES_FR: Record<string, string> = {
  Father: "en tant que père",
  Mother: "en tant que mère",
};

/**
 * Create page for a parent — same shape as `NewChildPage`: a page (not a
 * modal), matching the pattern already used for adding a new entity in
 * this application. Uses `useCreateParent`/`useCreateParentDocument`/
 * `useAddParentToChild` rather than calling the `parents-api.ts`/
 * `parent-documents-api.ts`/`child-parents-api.ts` functions directly
 * (architecture rule for this step).
 *
 * As of Step 9.7.1, this page also doubles as the "Ajouter le père"/
 * "Ajouter la mère" entry point from `ChildDetailPage`: when reached
 * with `?childId=<id>&relation=<Father|Mother>` in the URL (see
 * `ChildDocumentsTable`), it automatically links the newly created
 * parent to that child via `add_parent_to_child_command` right after
 * creation, then returns to the Child Profile instead of the Parents
 * list. Reached without those params (the normal "Ajouter un parent"
 * entry point from `ParentsPage`), behavior is unchanged from Step
 * 9.6.6 — no linking, returns to `/parents`.
 */
export function NewParentPage() {
  const navigate = useNavigate();
  const [searchParams] = useSearchParams();
  const { createParent, loading } = useCreateParent();
  const { createParentDocument } = useCreateParentDocument();
  const { addParentToChild } = useAddParentToChild();

  const childIdParam = searchParams.get("childId");
  const relationParam = searchParams.get("relation");
  const childId = childIdParam ? Number(childIdParam) : null;
  const relation = childId !== null && !Number.isNaN(childId) ? relationParam : null;

  function handleCancel() {
    navigate(childId !== null ? `/children/${childId}` : "/parents");
  }

  async function handleSubmit(
    values: ParentFormValues,
    identityDocumentPath: string | null,
    authorizationDocumentPath: string | null,
  ) {
    if (loading) return; // guards against a double Enter/click before state settles

    try {
      const parent = await createParent(values);

      // The parent must exist (it needs an id) before a document can be
      // attached to it, so both uploads always happen as a second step,
      // after creation succeeds — never in the same request. Each is
      // independent: one failing never blocks the other, and neither
      // ever causes the newly-created parent to be deleted — same
      // pattern as `NewChildPage`'s photo/certificate imports.
      if (identityDocumentPath) {
        try {
          await createParentDocument({
            parent_id: parent.id,
            document_type: "identity",
            source_path: identityDocumentPath,
          });
        } catch (docError) {
          console.error("[parents] create_parent_document_command (identity) failed:", docError);
          toast.warning("Le parent a été enregistré, mais la pièce d'identité n'a pas pu être ajoutée.");
        }
      }

      if (authorizationDocumentPath) {
        try {
          await createParentDocument({
            parent_id: parent.id,
            document_type: "authorization",
            source_path: authorizationDocumentPath,
          });
        } catch (docError) {
          console.error("[parents] create_parent_document_command (authorization) failed:", docError);
          toast.warning("Le parent a été enregistré, mais l'autorisation n'a pas pu être ajoutée.");
        }
      }

      // Auto-link to the originating child, when this page was reached
      // from `ChildDetailPage`'s "Ajouter le père"/"Ajouter la mère"
      // button. Runs after the parent (and its optional documents)
      // already exist, exactly like the document uploads above: it
      // never blocks or rolls back the newly-created parent if it
      // fails — the parent still exists and can be linked manually
      // later (once child-parent linking UI exists).
      if (childId !== null && relation) {
        try {
          await addParentToChild({ child_id: childId, parent_id: parent.id, relation });
        } catch (linkError) {
          console.error("[parents] add_parent_to_child_command failed:", linkError);
          toast.warning("Le parent a été enregistré, mais n'a pas pu être lié à l'enfant.");
        }
      }

      toast.success("Parent ajouté avec succès.");
      // Never splice the new parent into local state by hand: navigating
      // back remounts the destination page, whose own hook re-fetches
      // from the backend — same convention as `NewChildPage` (rule 54).
      // Returns to the Child Profile when created from that context,
      // otherwise to the Parents list as before Step 9.7.1.
      navigate(childId !== null ? `/children/${childId}` : "/parents");
    } catch (error) {
      // Technical detail is logged for developers only; the toast shown
      // to the user stays a clean, French message — the backend's own
      // Validation message when there is one, otherwise a generic
      // fallback (never a raw Rust/SQLite error) — same convention as
      // `NewChildPage`.
      console.error("[parents] create_parent_command failed:", error);
      const apiError = error as Partial<ParentApiError> | undefined;
      if (apiError?.kind === "Validation" && apiError.message) {
        toast.error(apiError.message);
      } else {
        toast.error("Impossible d'enregistrer le parent.");
      }
    }
  }

  return (
    <div>
      <Button variant="ghost" size="sm" className="mb-3" onClick={handleCancel}>
        <ArrowLeft className="size-4" />
        {childId !== null ? "Retour à la fiche de l'enfant" : "Retour aux parents"}
      </Button>

      <PageHeader
        title={relation ? (RELATION_TITLES_FR[relation] ?? "Ajouter un parent") : "Ajouter un parent"}
        subtitle={
          relation
            ? `Ce parent sera automatiquement lié à l'enfant ${RELATION_LINK_PHRASES_FR[relation] ?? ""}.`
            : "Enregistrez les informations principales du parent."
        }
      />

      <div className="max-w-3xl">
        <ParentForm onSubmit={handleSubmit} onCancel={handleCancel} submitting={loading} />
      </div>
    </div>
  );
}
