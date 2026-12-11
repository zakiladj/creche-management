import { useState } from "react";
import { useNavigate } from "react-router";
import { ArrowLeft } from "lucide-react";
import { toast } from "sonner";

import { PageHeader } from "@/components/page-header";
import { Button } from "@/components/ui/button";

import { ChildForm } from "../components/child-form";
import { createChild, importChildMedicalCertificate, importChildPhoto } from "../api/children-api";
import { toChildMutationInput } from "../lib/child-form-mapper";
import type { ChildFormValues } from "../schemas/child-schema";
import type { ChildApiError } from "../types/child";

export function NewChildPage() {
  const navigate = useNavigate();
  const [submitting, setSubmitting] = useState(false);

  function handleCancel() {
    navigate("/children");
  }

  async function handleSubmit(
    values: ChildFormValues,
    photoSourcePath: string | null,
    certificateSourcePath: string | null,
  ) {
    if (submitting) return; // guards against a double Enter/click before state settles
    setSubmitting(true);

    try {
      const child = await createChild(toChildMutationInput(values));

      // The child must exist (it needs an id) before a photo or
      // certificate can be attached to it, so both imports always happen
      // as a second step, after creation succeeds — never in the same
      // request. Each is independent: one failing never blocks the other,
      // and neither ever causes the newly-created child to be deleted.
      if (photoSourcePath) {
        try {
          await importChildPhoto(child.id, photoSourcePath);
        } catch (photoError) {
          console.error("[children] import_child_photo failed:", photoError);
          toast.warning("L'enfant a été enregistré, mais la photo n'a pas pu être ajoutée.");
        }
      }

      if (certificateSourcePath) {
        try {
          await importChildMedicalCertificate(child.id, certificateSourcePath);
        } catch (certificateError) {
          console.error("[children] import_child_medical_certificate failed:", certificateError);
          toast.warning(
            "L'enfant a été enregistré, mais le certificat médical n'a pas pu être ajouté.",
          );
        }
      }

      toast.success("Enfant ajouté avec succès.");
      navigate("/children");
    } catch (error) {
      // Technical detail (kind, raw message) is logged for developers only;
      // the toast shown to the user stays a clean, French message — the
      // backend's own Validation message when there is one, otherwise a
      // generic fallback (never a raw Rust/SQLite error).
      console.error("[children] create_child failed:", error);
      const apiError = error as Partial<ChildApiError> | undefined;
      if (apiError?.kind === "Validation" && apiError.message) {
        toast.error(apiError.message);
      } else {
        toast.error("Impossible d'enregistrer l'enfant.");
      }
      setSubmitting(false);
    }
  }

  return (
    <div>
      <Button variant="ghost" size="sm" className="mb-3" onClick={handleCancel}>
        <ArrowLeft className="size-4" />
        Retour aux enfants
      </Button>

      <PageHeader
        title="Ajouter un enfant"
        subtitle="Enregistrez les informations principales de l'enfant."
      />

      <div className="max-w-3xl">
        <ChildForm onSubmit={handleSubmit} onCancel={handleCancel} submitting={submitting} />
      </div>
    </div>
  );
}
