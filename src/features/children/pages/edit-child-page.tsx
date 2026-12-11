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

import { ChildForm } from "../components/child-form";
import {
  importChildMedicalCertificate,
  importChildPhoto,
  openChildMedicalCertificate,
  updateChild,
} from "../api/children-api";
import { useChild } from "../hooks/use-child";
import { useChildPhotoPreview } from "../hooks/use-child-photo-preview";
import { toChildFormValues, toChildMutationInput } from "../lib/child-form-mapper";
import type { ChildFormValues } from "../schemas/child-schema";
import type { ChildApiError } from "../types/child";

function EditPageSkeleton() {
  return (
    <div className="flex max-w-3xl flex-col gap-5">
      {Array.from({ length: 4 }, (_, index) => (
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

export function EditChildPage() {
  const params = useParams<{ id: string }>();
  const childId = Number(params.id);
  const navigate = useNavigate();

  const { child, loading, error, notFound, reload } = useChild(childId);
  const { photoUrl, photoLoading } = useChildPhotoPreview(childId);
  const [submitting, setSubmitting] = useState(false);

  function handleBackToList() {
    navigate("/children");
  }

  function handleBackToProfile() {
    navigate(`/children/${childId}`);
  }

  async function handleOpenCertificate() {
    try {
      await openChildMedicalCertificate(childId);
    } catch (err) {
      console.error("[children] open_child_medical_certificate failed:", err);
      toast.error("Impossible d'ouvrir le certificat médical.");
    }
  }

  async function handleSubmit(
    values: ChildFormValues,
    photoSourcePath: string | null,
    certificateSourcePath: string | null,
  ) {
    if (submitting) return; // guards against a double Enter/click before state settles
    setSubmitting(true);

    try {
      await updateChild(childId, toChildMutationInput(values));

      // The existing photo/certificate are left untouched until the main
      // update succeeds, and each replacement import is independent — one
      // failing never blocks the other or undoes the successful update.
      if (photoSourcePath) {
        try {
          await importChildPhoto(childId, photoSourcePath);
        } catch (photoError) {
          console.error("[children] import_child_photo failed:", photoError);
          toast.warning("Les informations ont été mises à jour, mais la photo n'a pas pu être ajoutée.");
        }
      }

      if (certificateSourcePath) {
        try {
          await importChildMedicalCertificate(childId, certificateSourcePath);
        } catch (certificateError) {
          console.error("[children] import_child_medical_certificate failed:", certificateError);
          toast.warning(
            "Les informations ont été mises à jour, mais le certificat médical n'a pas pu être ajouté.",
          );
        }
      }

      toast.success("Informations de l'enfant mises à jour avec succès.");
      navigate(`/children/${childId}`);
    } catch (err) {
      // Technical detail is logged for developers only; the toast shown to
      // the user stays a clean, French message — the backend's own
      // Validation message when there is one, otherwise a generic
      // fallback (never a raw Rust/SQLite error).
      console.error("[children] update_child failed:", err);
      const apiError = err as Partial<ChildApiError> | undefined;
      if (apiError?.kind === "Validation" && apiError.message) {
        toast.error(apiError.message);
      } else {
        toast.error("Impossible de mettre à jour les informations de l'enfant.");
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
            title="Enfant introuvable"
            description="Cet enfant n'existe pas ou n'est plus disponible."
          />
          <Button variant="outline" size="sm" onClick={handleBackToList}>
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
        <>
          <PageHeader
            title="Modifier l'enfant"
            subtitle="Mettez à jour les informations de l'enfant."
          />
          <div className="max-w-3xl">
            <ChildForm
              onSubmit={handleSubmit}
              onCancel={handleBackToProfile}
              submitting={submitting}
              defaultValues={toChildFormValues(child)}
              initialPhotoPreviewUrl={photoUrl}
              initialCertificateFileName={child.medical_certificate_name}
              onOpenCertificate={child.medical_certificate_name ? handleOpenCertificate : undefined}
            />
          </div>
        </>
      ) : null}
    </div>
  );
}
