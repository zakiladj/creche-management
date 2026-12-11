import type { ReactNode } from "react";
import { useNavigate, useParams } from "react-router";
import { ArrowLeft, ExternalLink, FileText, User } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";

import { useTeachersLookup } from "@/features/classes/hooks/use-teachers-lookup";
import { ChildPaymentSection } from "@/features/finance/components/child-payment-section";
import { useChildParents } from "@/features/parents/hooks/use-child-parents";
import { PaymentHistoryCard } from "@/features/subscriptions/components/payment-history-card";

import { openChildMedicalCertificate } from "../api/children-api";
import { AssignClassDialog } from "../components/assign-class-dialog";
import { ChildDocumentsTable } from "../components/child-documents-table";
import { ChildStatusBadge } from "../components/child-status-badge";
import { ChildSubscriptionSection } from "../components/child-subscription-section";
import { RemoveClassDialog } from "../components/remove-class-dialog";
import { useChild } from "../hooks/use-child";
import { useChildPhotoPreview } from "../hooks/use-child-photo-preview";
import { useClassesForSelection } from "../hooks/use-classes-for-selection";
import { GENDER_LABELS, STATUS_LABELS, formatAgeFr, formatDateFr } from "../lib/child-format";

const EMPTY_MEDICAL_VALUE = "Aucune information renseignée";
const EMPTY_NOTES_VALUE = "Aucune note enregistrée.";
const EMPTY_CERTIFICATE_VALUE = "Aucun certificat médical ajouté.";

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

export function ChildDetailPage() {
  const params = useParams<{ id: string }>();
  const childId = Number(params.id);
  const navigate = useNavigate();

  const { child, loading, error, notFound, reload } = useChild(childId);
  const { photoUrl } = useChildPhotoPreview(childId);
  const { childParents, loading: childParentsLoading, reload: reloadChildParents } = useChildParents(childId);
  const { classes } = useClassesForSelection();
  const { teachersById } = useTeachersLookup();

  function handleBack() {
    navigate("/children");
  }

  /**
   * After an assign/remove mutation, the child returned by the command
   * is discarded on purpose — the page re-fetches from `get_child`
   * (rule 54: a successful mutation refreshes real SQLite-backed UI,
   * never a locally-patched copy).
   */
  function handleClassChanged() {
    reload();
  }

  async function handleOpenCertificate() {
    try {
      await openChildMedicalCertificate(childId);
    } catch (err) {
      console.error("[children] open_child_medical_certificate failed:", err);
      toast.error("Impossible d'ouvrir le certificat médical.");
    }
  }

  return (
    <div>
      <Button variant="ghost" size="sm" className="mb-3" onClick={handleBack}>
        <ArrowLeft className="size-4" />
        Retour aux enfants
      </Button>

      {loading ? (
        <DetailPageSkeleton />
      ) : notFound ? (
        <div className="flex flex-col items-center gap-3">
          <EmptyState
            icon={User}
            title="Enfant introuvable"
            description="Cet enfant n'existe pas ou n'est plus disponible."
          />
          <Button variant="outline" size="sm" onClick={handleBack}>
            Retour aux enfants
          </Button>
        </div>
      ) : error ? (
        <ErrorState
          title="Impossible de charger la fiche de l'enfant."
          description={error}
          onRetry={reload}
        />
      ) : child ? (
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
                {child.first_name} {child.last_name}
              </h2>
              <div className="flex items-center gap-2 text-sm text-muted-foreground">
                <span>{child.registration_number}</span>
                <ChildStatusBadge status={child.status} />
              </div>
            </div>
          </div>

          <Card>
            <CardHeader>
              <CardTitle>Informations personnelles</CardTitle>
            </CardHeader>
            <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
              <DetailField label="Prénom" value={child.first_name} />
              <DetailField label="Nom" value={child.last_name} />
              <DetailField label="Date de naissance" value={formatDateFr(child.date_of_birth)} />
              <DetailField label="Âge" value={formatAgeFr(child.date_of_birth)} />
              <DetailField label="Sexe" value={GENDER_LABELS[child.gender]} />
              <DetailField label="Lieu de naissance" value={child.place_of_birth ?? "—"} />
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Contact</CardTitle>
            </CardHeader>
            <CardContent>
              <DetailField label="Téléphone principal" value={child.primary_phone ?? "—"} />
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Inscription</CardTitle>
            </CardHeader>
            <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
              <DetailField label="N° d'inscription" value={child.registration_number} />
              <DetailField label="Date d'inscription" value={formatDateFr(child.enrollment_date)} />
              <DetailField label="Groupe" value={child.group_name ?? "—"} />
              <DetailField label="Statut" value={STATUS_LABELS[child.status]} />
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Classe</CardTitle>
            </CardHeader>
            <CardContent>
              {(() => {
                const currentClass = classes.find((cls) => cls.id === child.class_id);
                const teacher = currentClass ? teachersById.get(currentClass.teacher_id) : undefined;

                return (
                  <div className="flex flex-wrap items-center justify-between gap-3">
                    <div className="flex flex-col gap-1">
                      <span className="text-sm text-foreground">
                        {child.class_id === null
                          ? "Aucune classe affectée"
                          : (currentClass?.name ?? "Classe introuvable")}
                      </span>
                      {currentClass ? (
                        <span className="text-xs text-muted-foreground">
                          {teacher ? `${teacher.first_name} ${teacher.last_name}` : "—"} ·{" "}
                          {currentClass.available_places}/{currentClass.capacity} places disponibles
                        </span>
                      ) : null}
                    </div>
                    <div className="flex gap-2">
                      <AssignClassDialog
                        childId={child.id}
                        currentClassId={child.class_id}
                        triggerLabel={child.class_id === null ? "Assigner une classe" : "Changer de classe"}
                        onAssigned={handleClassChanged}
                      />
                      {child.class_id !== null ? (
                        <RemoveClassDialog childId={child.id} onRemoved={handleClassChanged} />
                      ) : null}
                    </div>
                  </div>
                );
              })()}
            </CardContent>
          </Card>

          <ChildSubscriptionSection child={child} classes={classes} childParents={childParents} />

          <ChildPaymentSection child={child} />

          <PaymentHistoryCard child={child} />

          <Card>
            <CardHeader>
              <CardTitle>Informations médicales</CardTitle>
            </CardHeader>
            <CardContent className="flex flex-col gap-4">
              <DetailField label="Allergies" value={child.allergies ?? EMPTY_MEDICAL_VALUE} />
              <DetailField label="Notes médicales" value={child.medical_notes ?? EMPTY_MEDICAL_VALUE} />
              <div className="flex flex-col gap-1">
                <span className="text-xs font-medium text-muted-foreground">Certificat médical</span>
                {child.medical_certificate_name ? (
                  <div className="flex flex-wrap items-center gap-3">
                    <FileText className="size-4 shrink-0 text-muted-foreground" />
                    <span className="text-sm text-foreground">{child.medical_certificate_name}</span>
                    <Button variant="outline" size="sm" onClick={handleOpenCertificate}>
                      <ExternalLink className="size-3.5" />
                      Ouvrir le certificat
                    </Button>
                  </div>
                ) : (
                  <span className="text-sm text-foreground">{EMPTY_CERTIFICATE_VALUE}</span>
                )}
              </div>
            </CardContent>
          </Card>

          <ChildDocumentsTable
            child={child}
            childParents={childParents}
            childParentsLoading={childParentsLoading}
            onChildParentsChanged={reloadChildParents}
          />

          <Card>
            <CardHeader>
              <CardTitle>Notes</CardTitle>
            </CardHeader>
            <CardContent>
              <p className="text-sm text-foreground">{child.notes ?? EMPTY_NOTES_VALUE}</p>
            </CardContent>
          </Card>
        </div>
      ) : null}
    </div>
  );
}
