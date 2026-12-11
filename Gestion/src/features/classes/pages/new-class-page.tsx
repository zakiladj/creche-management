import { useNavigate } from "react-router";
import { ArrowLeft } from "lucide-react";
import { toast } from "sonner";

import { PageHeader } from "@/components/page-header";
import { Button } from "@/components/ui/button";

import { ClassForm } from "../components/class-form";
import { useCreateClass } from "../hooks/use-create-class";
import { toClassMutationInput } from "../lib/class-form-mapper";
import type { ClassFormValues } from "../schemas/class-schema";
import type { ClassApiError } from "../types/class";

/**
 * Create page for a class — same shape as `NewEmployeePage`: a page
 * (not a modal), using `useCreateClass` rather than calling
 * `classes-api.ts` directly (architecture rule for this step).
 */
export function NewClassPage() {
  const navigate = useNavigate();
  const { createClass, loading } = useCreateClass();

  function handleCancel() {
    navigate("/groups");
  }

  async function handleSubmit(values: ClassFormValues) {
    if (loading) return; // guards against a double Enter/click before state settles

    try {
      await createClass(toClassMutationInput(values));

      toast.success("Classe ajoutée avec succès.");
      // Never splice the new class into local state by hand: navigating
      // back to `/groups` remounts `ClassesPage`, whose `useClasses`
      // hook re-fetches from `list_classes_command` — same convention
      // as `NewEmployeePage`/`NewParentPage` (rule 54).
      navigate("/groups");
    } catch (error) {
      // Technical detail is logged for developers only; the toast shown
      // to the user stays a clean, French message — the backend's own
      // Validation message when there is one (including the
      // responsible-teacher business rule), otherwise a generic
      // fallback (never a raw Rust/SQLite error) — same convention as
      // `NewEmployeePage`.
      console.error("[classes] create_class_command failed:", error);
      const apiError = error as Partial<ClassApiError> | undefined;
      if (apiError?.kind === "Validation" && apiError.message) {
        toast.error(apiError.message);
      } else {
        toast.error("Impossible d'enregistrer la classe.");
      }
    }
  }

  return (
    <div>
      <Button variant="ghost" size="sm" className="mb-3" onClick={handleCancel}>
        <ArrowLeft className="size-4" />
        Retour aux classes
      </Button>

      <PageHeader
        title="Ajouter une classe"
        subtitle="Enregistrez les informations principales de la classe."
      />

      <div className="max-w-3xl">
        <ClassForm onSubmit={handleSubmit} onCancel={handleCancel} submitting={loading} />
      </div>
    </div>
  );
}
