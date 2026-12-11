import { useState } from "react";
import { Building2, Pencil } from "lucide-react";
import { toast } from "sonner";

import { PageHeader } from "@/components/page-header";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";

import { BackupSettingsCard } from "@/features/backup/components/backup-settings-card";

import { CrecheSettingsDetailCard } from "../components/creche-settings-detail-card";
import { CrecheSettingsForm } from "../components/creche-settings-form";
import { importCrecheLogo } from "../api/creche-settings-api";
import { useCrecheLogoPreview } from "../hooks/use-creche-logo-preview";
import { useCrecheSettings } from "../hooks/use-creche-settings";
import { useSaveCrecheSettings } from "../hooks/use-save-creche-settings";
import { toCrecheSettingsFormValues, toCrecheSettingsMutationInput } from "../lib/creche-settings-form-mapper";
import type { CrecheSettingsFormValues } from "../schemas/creche-settings-schema";
import type { CrecheSettingsApiError } from "../types/creche-settings";

function SettingsPageSkeleton() {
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
 * `/settings/creche` (Phase 10.5) — a genuine singleton page, unlike
 * every other entity in this project (no list, no separate "New"/"Edit"
 * routes, no id in the URL): it starts in a read-only "view" mode
 * (`CrecheSettingsDetailCard`) with a "Modifier" button, switches the
 * *same* page into an editable form (`CrecheSettingsForm`) on click,
 * and "Enregistrer" saves and switches back to view mode — the exact
 * two actions this phase's own spec names. Before anything has ever
 * been saved (`settings === null`), the page shows an empty state with
 * a "Configurer" action instead of a blank read-only card with nothing
 * to show.
 */
export function CrecheSettingsPage() {
  const { settings, loading, error, reload } = useCrecheSettings();
  const { logoUrl, logoLoading, reload: reloadLogo } = useCrecheLogoPreview();
  const { saveCrecheSettings } = useSaveCrecheSettings();
  const [editing, setEditing] = useState(false);
  const [submitting, setSubmitting] = useState(false);

  function handleStartEditing() {
    setEditing(true);
  }

  function handleCancelEditing() {
    setEditing(false);
  }

  async function handleSubmit(values: CrecheSettingsFormValues, logoSourcePath: string | null) {
    if (submitting) return; // guards against a double Enter/click before state settles
    setSubmitting(true);

    try {
      await saveCrecheSettings(toCrecheSettingsMutationInput(values));

      // The general information already succeeded, so the logo is
      // attached independently afterward — failing never blocks or
      // undoes the already-successful save. Same pattern
      // `EditEmployeePage` uses for its own photo/document uploads.
      if (logoSourcePath) {
        try {
          await importCrecheLogo(logoSourcePath);
        } catch (logoError) {
          console.error("[settings] import_creche_logo_command failed:", logoError);
          toast.warning("Les informations ont été enregistrées, mais le logo n'a pas pu être ajouté.");
        }
      }

      toast.success("Informations de la crèche enregistrées avec succès.");
      // Never splice the save into local state by hand: re-fetch from
      // the backend, the same rule-54 convention every other page in
      // this project follows.
      reload();
      reloadLogo();
      setEditing(false);
    } catch (err) {
      console.error("[settings] save_creche_settings_command failed:", err);
      const apiError = err as Partial<CrecheSettingsApiError> | undefined;
      if (apiError?.kind === "Validation" && apiError.message) {
        toast.error(apiError.message);
      } else {
        toast.error("Impossible d'enregistrer les informations de la crèche.");
      }
      setSubmitting(false);
      return;
    }
    setSubmitting(false);
  }

  const isLoading = loading || logoLoading;

  return (
    <div>
      <PageHeader
        title="Crèche"
        subtitle="Gérez les informations générales de votre crèche, utilisées automatiquement sur les documents générés."
      />

      {isLoading ? (
        <SettingsPageSkeleton />
      ) : error ? (
        <ErrorState
          title="Impossible de charger les informations de la crèche."
          description={error}
          onRetry={reload}
        />
      ) : editing ? (
        <div className="max-w-3xl">
          <CrecheSettingsForm
            onSubmit={handleSubmit}
            onCancel={handleCancelEditing}
            submitting={submitting}
            defaultValues={settings ? toCrecheSettingsFormValues(settings) : undefined}
            initialLogoPreviewUrl={logoUrl}
          />
        </div>
      ) : settings === null ? (
        <div className="flex max-w-3xl flex-col items-center gap-3">
          <EmptyState
            icon={Building2}
            title="Aucune information enregistrée"
            description="Configurez les informations de votre crèche pour qu'elles apparaissent automatiquement sur les documents générés."
          />
          <Button onClick={handleStartEditing}>
            <Pencil className="size-4" />
            Configurer
          </Button>
        </div>
      ) : (
        <div className="flex max-w-3xl flex-col gap-5">
          <CrecheSettingsDetailCard settings={settings} logoUrl={logoUrl} />
          <div className="flex justify-end">
            <Button onClick={handleStartEditing}>
              <Pencil className="size-4" />
              Modifier
            </Button>
          </div>
        </div>
      )}

      {/*
        Phase 17: "Sauvegarde et restauration" — a new, independent
        section within this existing Settings page (never a new
        route/nav item). Always visible regardless of whether the
        crèche-identity form above is being edited, loading, or
        empty — backup configuration is a separate concern from the
        crèche's own identity fields.
      */}
      <div className="mt-5 max-w-3xl">
        <BackupSettingsCard />
      </div>
    </div>
  );
}
