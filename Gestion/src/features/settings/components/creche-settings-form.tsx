import { useState } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Loader2, Save } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";

import { CrecheLogoField } from "./creche-logo-field";
import { readImagePreview, selectLogoFile } from "../api/creche-settings-api";
import {
  crecheSettingsFormDefaultValues,
  crecheSettingsFormSchema,
  type CrecheSettingsFormValues,
} from "../schemas/creche-settings-schema";

interface CrecheSettingsFormProps {
  /**
   * `logoSourcePath` is the path the user picked via the native
   * dialog, or `null` if left unchanged.
   */
  onSubmit: (values: CrecheSettingsFormValues, logoSourcePath: string | null) => void | Promise<void>;
  onCancel: () => void;
  submitting: boolean;
  /** Pre-fills the form for editing; omitted (first save) falls back to the empty defaults. */
  defaultValues?: Partial<CrecheSettingsFormValues>;
  /** The already-saved logo, shown until the user picks a replacement. */
  initialLogoPreviewUrl?: string | null;
}

interface FieldErrorProps {
  message?: string;
}

function FieldError({ message }: FieldErrorProps) {
  if (!message) return null;
  return (
    <p role="alert" className="text-xs text-destructive">
      {message}
    </p>
  );
}

/**
 * The one form both the very first save and every subsequent edit
 * reuse (rule 50, applied to a singleton this time rather than a
 * create/edit page pair) — owns its own validation (React Hook Form +
 * Zod) and rendering; the caller only supplies what happens on
 * submit/cancel and whether a submission is in flight.
 */
export function CrecheSettingsForm({
  onSubmit,
  onCancel,
  submitting,
  defaultValues,
  initialLogoPreviewUrl = null,
}: CrecheSettingsFormProps) {
  const {
    register,
    handleSubmit,
    formState: { errors },
  } = useForm<CrecheSettingsFormValues>({
    resolver: zodResolver(crecheSettingsFormSchema),
    defaultValues: defaultValues ?? crecheSettingsFormDefaultValues,
  });

  // `logoSourcePath` is only set once the user picks a *new* file — it
  // is the one thing `onSubmit` needs to decide whether to call the
  // logo import command at all. `logoPreviewUrl` is purely what the
  // avatar displays, and starts at the already-saved logo when editing.
  const [logoSourcePath, setLogoSourcePath] = useState<string | null>(null);
  const [logoPreviewUrl, setLogoPreviewUrl] = useState<string | null>(initialLogoPreviewUrl);
  const [logoLoading, setLogoLoading] = useState(false);

  async function handleChooseLogo() {
    const path = await selectLogoFile();
    if (!path) return;

    setLogoLoading(true);
    try {
      const previewUrl = await readImagePreview(path);
      setLogoSourcePath(path);
      setLogoPreviewUrl(previewUrl);
    } catch (error) {
      console.error("[settings] read_image_preview failed:", error);
      toast.error("Impossible de lire l'image sélectionnée.");
    } finally {
      setLogoLoading(false);
    }
  }

  /** Only ever undoes a pending, unsaved replacement — reverts to whatever was displayed before it. */
  function handleRemoveLogo() {
    setLogoSourcePath(null);
    setLogoPreviewUrl(initialLogoPreviewUrl);
  }

  return (
    <form onSubmit={handleSubmit((values) => onSubmit(values, logoSourcePath))} noValidate className="flex flex-col gap-5">
      <CrecheLogoField
        previewUrl={logoPreviewUrl}
        loading={logoLoading}
        hasPendingSelection={logoSourcePath !== null}
        onChoose={handleChooseLogo}
        onRemove={handleRemoveLogo}
      />

      <Card>
        <CardHeader>
          <CardTitle>Informations de la crèche</CardTitle>
        </CardHeader>
        <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <div className="flex flex-col gap-1.5 sm:col-span-2">
            <Label htmlFor="name">Nom de la crèche *</Label>
            <Input
              id="name"
              placeholder="Ex. Crèche Ali Wa Meriem"
              aria-invalid={!!errors.name}
              aria-describedby={errors.name ? "name-error" : undefined}
              {...register("name")}
            />
            <span id="name-error">
              <FieldError message={errors.name?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5 sm:col-span-2">
            <Label htmlFor="address">Adresse</Label>
            <Input
              id="address"
              placeholder="Ex. 11 Rue Djouhel Boumedien, Sidi Bel Abbes"
              aria-invalid={!!errors.address}
              aria-describedby={errors.address ? "address-error" : undefined}
              {...register("address")}
            />
            <span id="address-error">
              <FieldError message={errors.address?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="phone">Téléphone</Label>
            <Input
              id="phone"
              placeholder="Ex. 0550 00 00 00"
              aria-invalid={!!errors.phone}
              aria-describedby={errors.phone ? "phone-error" : undefined}
              {...register("phone")}
            />
            <span id="phone-error">
              <FieldError message={errors.phone?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="secondary_phone">Téléphone secondaire</Label>
            <Input
              id="secondary_phone"
              placeholder="Ex. 0660 00 00 00"
              aria-invalid={!!errors.secondary_phone}
              aria-describedby={errors.secondary_phone ? "secondary_phone-error" : undefined}
              {...register("secondary_phone")}
            />
            <span id="secondary_phone-error">
              <FieldError message={errors.secondary_phone?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="email">Email</Label>
            <Input
              id="email"
              type="email"
              placeholder="Ex. contact@creche.dz"
              aria-invalid={!!errors.email}
              aria-describedby={errors.email ? "email-error" : undefined}
              {...register("email")}
            />
            <span id="email-error">
              <FieldError message={errors.email?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="registration_number">N° registre</Label>
            <Input
              id="registration_number"
              placeholder="Ex. RC-2026-001"
              aria-invalid={!!errors.registration_number}
              aria-describedby={errors.registration_number ? "registration_number-error" : undefined}
              {...register("registration_number")}
            />
            <span id="registration_number-error">
              <FieldError message={errors.registration_number?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5 sm:col-span-2">
            <Label htmlFor="director_name">Nom responsable</Label>
            <Input
              id="director_name"
              placeholder="Ex. Amina Kadi"
              aria-invalid={!!errors.director_name}
              aria-describedby={errors.director_name ? "director_name-error" : undefined}
              {...register("director_name")}
            />
            <span id="director_name-error">
              <FieldError message={errors.director_name?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5 sm:col-span-2">
            <Label htmlFor="description">Description</Label>
            <Textarea
              id="description"
              rows={3}
              aria-invalid={!!errors.description}
              aria-describedby={errors.description ? "description-error" : undefined}
              {...register("description")}
            />
            <span id="description-error">
              <FieldError message={errors.description?.message} />
            </span>
          </div>
        </CardContent>
      </Card>

      <div className="flex justify-end gap-2">
        <Button type="button" variant="outline" onClick={onCancel} disabled={submitting}>
          Annuler
        </Button>
        <Button type="submit" disabled={submitting}>
          {submitting ? <Loader2 className="size-4 animate-spin" /> : <Save className="size-4" />}
          Enregistrer
        </Button>
      </div>
    </form>
  );
}
