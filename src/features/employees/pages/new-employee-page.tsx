import { useNavigate } from "react-router";
import { ArrowLeft } from "lucide-react";
import { toast } from "sonner";

import { PageHeader } from "@/components/page-header";
import { Button } from "@/components/ui/button";

import { importEmployeeDiploma, importEmployeeIdentityDocument, importEmployeePhoto } from "../api/employees-api";
import { EmployeeForm } from "../components/employee-form";
import { useCreateEmployee } from "../hooks/use-create-employee";
import { toEmployeeMutationInput } from "../lib/employee-form-mapper";
import type { EmployeeFormValues } from "../schemas/employee-schema";
import type { EmployeeApiError } from "../types/employee";

/**
 * Create page for an employee — same shape as `NewParentPage`: a page
 * (not a modal), using `useCreateEmployee` rather than calling
 * `employees-api.ts` directly (architecture rule for this step).
 * Photo/identity-document/diploma uploads (Phase 10.1.1) follow the
 * exact same create-then-attach pattern `NewParentPage` already uses
 * for its own documents: the employee must exist first (it needs an
 * id), each of the three optional files is then attached independently
 * afterward, and one failing never blocks the others or the
 * already-created employee.
 */
export function NewEmployeePage() {
  const navigate = useNavigate();
  const { createEmployee, loading } = useCreateEmployee();

  function handleCancel() {
    navigate("/employees");
  }

  async function handleSubmit(
    values: EmployeeFormValues,
    photoSourcePath: string | null,
    identityDocumentSourcePath: string | null,
    diplomaSourcePath: string | null,
  ) {
    if (loading) return; // guards against a double Enter/click before state settles

    try {
      const employee = await createEmployee(toEmployeeMutationInput(values));

      if (photoSourcePath) {
        try {
          await importEmployeePhoto(employee.id, photoSourcePath);
        } catch (photoError) {
          console.error("[employees] import_employee_photo_command failed:", photoError);
          toast.warning("L'employé a été enregistré, mais la photo n'a pas pu être ajoutée.");
        }
      }

      if (identityDocumentSourcePath) {
        try {
          await importEmployeeIdentityDocument(employee.id, identityDocumentSourcePath);
        } catch (docError) {
          console.error("[employees] import_employee_identity_document_command failed:", docError);
          toast.warning("L'employé a été enregistré, mais la pièce d'identité n'a pas pu être ajoutée.");
        }
      }

      if (diplomaSourcePath) {
        try {
          await importEmployeeDiploma(employee.id, diplomaSourcePath);
        } catch (docError) {
          console.error("[employees] import_employee_diploma_command failed:", docError);
          toast.warning("L'employé a été enregistré, mais le diplôme n'a pas pu être ajouté.");
        }
      }

      toast.success("Employé ajouté avec succès.");
      // Never splice the new employee into local state by hand:
      // navigating back to `/employees` remounts `EmployeesPage`, whose
      // `useEmployees` hook re-fetches from `list_employees_command` —
      // same convention as `NewParentPage`/`NewChildPage` (rule 54).
      navigate("/employees");
    } catch (error) {
      // Technical detail is logged for developers only; the toast shown
      // to the user stays a clean, French message — the backend's own
      // Validation message when there is one, otherwise a generic
      // fallback (never a raw Rust/SQLite error) — same convention as
      // `NewParentPage`.
      console.error("[employees] create_employee_command failed:", error);
      const apiError = error as Partial<EmployeeApiError> | undefined;
      if (apiError?.kind === "Validation" && apiError.message) {
        toast.error(apiError.message);
      } else {
        toast.error("Impossible d'enregistrer l'employé.");
      }
    }
  }

  return (
    <div>
      <Button variant="ghost" size="sm" className="mb-3" onClick={handleCancel}>
        <ArrowLeft className="size-4" />
        Retour aux employés
      </Button>

      <PageHeader
        title="Ajouter un employé"
        subtitle="Enregistrez les informations principales de l'employé."
      />

      <div className="max-w-3xl">
        <EmployeeForm onSubmit={handleSubmit} onCancel={handleCancel} submitting={loading} />
      </div>
    </div>
  );
}
