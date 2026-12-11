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

import {
  importEmployeeDiploma,
  importEmployeeIdentityDocument,
  importEmployeePhoto,
  openEmployeeDiploma,
  openEmployeeIdentityDocument,
} from "../api/employees-api";
import { EmployeeForm } from "../components/employee-form";
import { useEmployee } from "../hooks/use-employee";
import { useEmployeePhotoPreview } from "../hooks/use-employee-photo-preview";
import { useUpdateEmployee } from "../hooks/use-update-employee";
import { toEmployeeFormValues, toEmployeeMutationInput } from "../lib/employee-form-mapper";
import type { EmployeeFormValues } from "../schemas/employee-schema";
import type { EmployeeApiError } from "../types/employee";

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
 * Edit page for an employee (Phase 10.1, extended in Phase 10.1.1 with
 * photo/document replacement) — same shape as `EditParentPage`: loads
 * the entity (`useEmployee`), pre-fills the shared `EmployeeForm` via
 * `defaultValues` (rule 50 — the same component `NewEmployeePage`
 * already uses, never forked) and calls `useUpdateEmployee` on submit
 * (`Page → Component → Hook → API`, no direct `invoke()` here). A
 * replacement photo/identity-document/diploma is attached only after
 * the base update succeeds, non-blocking on failure — the exact
 * pattern `EditChildPage` uses for its own photo/certificate.
 *
 * `id`/`created_at`/`updated_at` are never rendered as editable inputs —
 * `update_employee_command` has no parameter for any of them, so there
 * is no code path through which this page could send a different value.
 */
export function EditEmployeePage() {
  const params = useParams<{ id: string }>();
  const employeeId = Number(params.id);
  const navigate = useNavigate();

  const { employee, loading, error, notFound, reload } = useEmployee(employeeId);
  const { photoUrl, photoLoading } = useEmployeePhotoPreview(employeeId);
  const { updateEmployee } = useUpdateEmployee();
  const [submitting, setSubmitting] = useState(false);

  function handleBackToList() {
    navigate("/employees");
  }

  function handleBackToProfile() {
    navigate(`/employees/${employeeId}`);
  }

  async function handleOpenIdentityDocument() {
    try {
      await openEmployeeIdentityDocument(employeeId);
    } catch (err) {
      console.error("[employees] open_employee_identity_document_command failed:", err);
      toast.error("Impossible d'ouvrir la pièce d'identité.");
    }
  }

  async function handleOpenDiploma() {
    try {
      await openEmployeeDiploma(employeeId);
    } catch (err) {
      console.error("[employees] open_employee_diploma_command failed:", err);
      toast.error("Impossible d'ouvrir le diplôme.");
    }
  }

  async function handleSubmit(
    values: EmployeeFormValues,
    photoSourcePath: string | null,
    identityDocumentSourcePath: string | null,
    diplomaSourcePath: string | null,
  ) {
    if (submitting) return; // guards against a double Enter/click before state settles
    setSubmitting(true);

    try {
      await updateEmployee(employeeId, toEmployeeMutationInput(values));

      // The base update already succeeded, so each optional file
      // replacement is attached independently afterward — one failing
      // never blocks the others or undoes the already-successful
      // update. Same pattern `EditChildPage` uses for photo/certificate.
      if (photoSourcePath) {
        try {
          await importEmployeePhoto(employeeId, photoSourcePath);
        } catch (photoError) {
          console.error("[employees] import_employee_photo_command failed:", photoError);
          toast.warning("Les informations ont été mises à jour, mais la photo n'a pas pu être ajoutée.");
        }
      }

      if (identityDocumentSourcePath) {
        try {
          await importEmployeeIdentityDocument(employeeId, identityDocumentSourcePath);
        } catch (docError) {
          console.error("[employees] import_employee_identity_document_command failed:", docError);
          toast.warning("Les informations ont été mises à jour, mais la pièce d'identité n'a pas pu être ajoutée.");
        }
      }

      if (diplomaSourcePath) {
        try {
          await importEmployeeDiploma(employeeId, diplomaSourcePath);
        } catch (docError) {
          console.error("[employees] import_employee_diploma_command failed:", docError);
          toast.warning("Les informations ont été mises à jour, mais le diplôme n'a pas pu être ajouté.");
        }
      }

      toast.success("Informations de l'employé mises à jour avec succès.");
      // Never splice the update into local state by hand: navigating to
      // `/employees/:id` remounts `EmployeeDetailPage`, whose own
      // `useEmployee` re-fetches — same rule-54 convention
      // `EditParentPage` already follows.
      navigate(`/employees/${employeeId}`);
    } catch (err) {
      // Technical detail is logged for developers only; the toast shown
      // to the user stays a clean, French message — the backend's own
      // Validation message when there is one, otherwise a generic
      // fallback (never a raw Rust/SQLite error) — same convention as
      // `EditParentPage`.
      console.error("[employees] update_employee_command failed:", err);
      const apiError = err as Partial<EmployeeApiError> | undefined;
      if (apiError?.kind === "Validation" && apiError.message) {
        toast.error(apiError.message);
      } else {
        toast.error("Impossible de mettre à jour les informations de l'employé.");
      }
      setSubmitting(false);
    }
  }

  const isLoading = loading || (!notFound && !error && photoLoading);

  return (
    <div>
      <Button variant="ghost" size="sm" className="mb-3" onClick={handleBackToProfile}>
        <ArrowLeft className="size-4" />
        Retour à la fiche
      </Button>

      {isLoading ? (
        <EditPageSkeleton />
      ) : notFound ? (
        <div className="flex flex-col items-center gap-3">
          <EmptyState
            icon={User}
            title="Employé introuvable"
            description="Cet employé n'existe pas ou n'est plus disponible."
          />
          <Button variant="outline" size="sm" onClick={handleBackToList}>
            Retour aux employés
          </Button>
        </div>
      ) : error ? (
        <ErrorState
          title="Impossible de charger la fiche de l'employé."
          description={error}
          onRetry={reload}
        />
      ) : employee ? (
        <>
          <PageHeader
            title="Modifier l'employé"
            subtitle="Mettez à jour les informations de l'employé."
          />
          <div className="max-w-3xl">
            <EmployeeForm
              onSubmit={handleSubmit}
              onCancel={handleBackToProfile}
              submitting={submitting}
              defaultValues={toEmployeeFormValues(employee)}
              initialPhotoPreviewUrl={photoUrl}
              initialIdentityDocumentFileName={employee.identity_document_name}
              initialDiplomaFileName={employee.diploma_name}
              onOpenIdentityDocument={employee.identity_document_name ? handleOpenIdentityDocument : undefined}
              onOpenDiploma={employee.diploma_name ? handleOpenDiploma : undefined}
            />
          </div>
        </>
      ) : null}
    </div>
  );
}
