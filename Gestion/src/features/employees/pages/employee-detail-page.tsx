import type { ReactNode } from "react";
import { useNavigate, useParams } from "react-router";
import { ArrowLeft, Eye, FileText, User } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";

import { openEmployeeDiploma, openEmployeeIdentityDocument } from "../api/employees-api";
import { EmployeeDetailCard } from "../components/employee-detail-card";
import { EmployeeStatusBadge } from "../components/employee-status-badge";
import { useEmployee } from "../hooks/use-employee";
import { useEmployeePhotoPreview } from "../hooks/use-employee-photo-preview";
import { EMPLOYEE_TYPE_LABELS, formatDateFr, formatSalaryFr } from "../lib/employee-format";

function DetailField({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-xs font-medium text-muted-foreground">{label}</span>
      <span className="text-sm text-foreground">{value}</span>
    </div>
  );
}

function DetailPageSkeleton() {
  return (
    <div className="flex flex-col gap-5">
      <div className="flex items-center gap-4">
        <Skeleton className="size-16 rounded-full" />
        <div className="flex flex-col gap-2">
          <Skeleton className="h-5 w-48" />
          <Skeleton className="h-4 w-32" />
        </div>
      </div>
      {Array.from({ length: 3 }, (_, index) => (
        <Card key={index}>
          <CardContent className="flex flex-col gap-3 pt-4">
            <Skeleton className="h-4 w-full max-w-64" />
            <Skeleton className="h-4 w-full max-w-48" />
          </CardContent>
        </Card>
      ))}
    </div>
  );
}

interface DocumentRowProps {
  label: string;
  fileName: string | null;
  onOpen: () => void;
}

/** One document row ("Pièce d'identité" / "Diplôme") — mirrors `ParentDocumentRow` in `ParentDetailPage` exactly. */
function DocumentRow({ label, fileName, onOpen }: DocumentRowProps) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-3 border-b border-border py-3 last:border-0">
      <div className="flex items-center gap-2">
        <FileText className="size-4 shrink-0 text-muted-foreground" />
        <span className="text-sm text-foreground">{label}</span>
      </div>
      {fileName ? (
        <div className="flex flex-wrap items-center gap-3">
          <span className="max-w-48 truncate text-sm text-muted-foreground">{fileName}</span>
          <Button variant="outline" size="sm" onClick={onOpen}>
            <Eye className="size-3.5" />
            Voir PDF
          </Button>
        </div>
      ) : (
        <span className="text-sm text-muted-foreground">Aucun document ajouté</span>
      )}
    </div>
  );
}

/**
 * Read-only Employee profile page ("Voir", Phase 10.1.1) — same
 * structure as `ParentDetailPage`: a back button, loading skeleton/
 * not-found/error/loaded branches driven by `useEmployee`, an avatar
 * with the saved photo (`useEmployeePhotoPreview`), and four sections:
 * Informations personnelles (`EmployeeDetailCard`), Informations
 * professionnelles, Documents, Informations d'embauche.
 */
export function EmployeeDetailPage() {
  const params = useParams<{ id: string }>();
  const employeeId = Number(params.id);
  const navigate = useNavigate();

  const { employee, loading, error, notFound, reload } = useEmployee(employeeId);
  const { photoUrl } = useEmployeePhotoPreview(employeeId);

  function handleBack() {
    navigate("/employees");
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

  return (
    <div>
      <Button variant="ghost" size="sm" className="mb-3" onClick={handleBack}>
        <ArrowLeft className="size-4" />
        Retour aux employés
      </Button>

      {loading ? (
        <DetailPageSkeleton />
      ) : notFound ? (
        <div className="flex flex-col items-center gap-3">
          <EmptyState
            icon={User}
            title="Employé introuvable"
            description="Cet employé n'existe pas ou n'est plus disponible."
          />
          <Button variant="outline" size="sm" onClick={handleBack}>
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
        <div className="flex flex-col gap-5">
          <div className="flex items-center gap-4">
            <Avatar size="lg" className="size-16">
              {photoUrl ? <AvatarImage src={photoUrl} alt="" /> : null}
              <AvatarFallback>
                <User className="size-6 text-muted-foreground" />
              </AvatarFallback>
            </Avatar>
            <div className="flex flex-col gap-1">
              <h2 className="text-lg font-semibold text-foreground">
                {employee.first_name} {employee.last_name}
              </h2>
              <div className="flex items-center gap-2 text-sm text-muted-foreground">
                <span>{EMPLOYEE_TYPE_LABELS[employee.employee_type]}</span>
                <EmployeeStatusBadge status={employee.status} />
              </div>
            </div>
          </div>

          <EmployeeDetailCard employee={employee} />

          <Card>
            <CardHeader>
              <CardTitle>Informations professionnelles</CardTitle>
            </CardHeader>
            <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
              <DetailField label="Type d'employé" value={EMPLOYEE_TYPE_LABELS[employee.employee_type]} />
              <DetailField label="Statut" value={<EmployeeStatusBadge status={employee.status} />} />
              <DetailField label="Niveau" value={employee.level ?? "—"} />
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Documents</CardTitle>
            </CardHeader>
            <CardContent>
              <div className="flex flex-col">
                <DocumentRow
                  label="Pièce d'identité"
                  fileName={employee.identity_document_name}
                  onOpen={handleOpenIdentityDocument}
                />
                <DocumentRow label="Diplôme" fileName={employee.diploma_name} onOpen={handleOpenDiploma} />
              </div>
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Informations d'embauche</CardTitle>
            </CardHeader>
            <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
              <DetailField
                label="Date d'embauche"
                value={employee.hire_date ? formatDateFr(employee.hire_date) : "—"}
              />
              <DetailField label="Salaire" value={employee.salary != null ? formatSalaryFr(employee.salary) : "—"} />
              <DetailField label="Code-barres" value={employee.barcode_code ?? "—"} />
            </CardContent>
          </Card>
        </div>
      ) : null}
    </div>
  );
}
