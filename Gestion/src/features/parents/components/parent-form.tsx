import { useState } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { FileText, Loader2, Save, Upload, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

import { selectParentDocumentFile } from "../api/parent-documents-api";
import { parentFormDefaultValues, parentFormSchema, type ParentFormValues } from "../schemas/parent-schema";

interface ParentFormProps {
  /**
   * `identityDocumentPath`/`authorizationDocumentPath` are the paths the
   * user picked via the native dialog, or `null` if left unselected —
   * same "extra params alongside the validated form values" shape as
   * `ChildFormProps.onSubmit`'s photo/certificate paths.
   */
  onSubmit: (
    values: ParentFormValues,
    identityDocumentPath: string | null,
    authorizationDocumentPath: string | null,
  ) => void | Promise<void>;
  onCancel: () => void;
  submitting: boolean;
  /** Pre-fills the form for a future Edit page; omitted (create) falls back to the empty defaults. */
  defaultValues?: Partial<ParentFormValues>;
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

/** Extracts a display file name from an OS path picked via the native dialog. */
function fileNameFromPath(path: string): string {
  return path.split(/[\\/]/).pop() || path;
}

interface ParentDocumentFieldProps {
  label: string;
  description: string;
  fileName: string | null;
  onChoose: () => void;
  onRemove: () => void;
}

/**
 * One document picker row — same visual pattern as
 * `ChildCertificateField` (empty state: a "Choisir un fichier" button;
 * selected: file name + "Changer"/"Retirer"), inlined here rather than
 * split into its own file since this form only ever uses it twice and
 * this step's scope only named `parent-form.tsx` as a file to update.
 * Unlike `ChildCertificateField`, there is no "Ouvrir" action — during
 * creation there is never an already-saved document to open yet.
 */
function ParentDocumentField({ label, description, fileName, onChoose, onRemove }: ParentDocumentFieldProps) {
  return (
    <div className="flex flex-col gap-1.5">
      <Label>{label}</Label>
      <p className="text-xs text-muted-foreground">{description}</p>

      {fileName ? (
        <div className="flex flex-wrap items-center gap-3 rounded-lg border border-input px-3 py-2">
          <FileText className="size-4 shrink-0 text-muted-foreground" />
          <span className="flex-1 truncate text-sm text-foreground">{fileName}</span>
          <div className="flex flex-wrap items-center gap-2">
            <Button type="button" variant="outline" size="sm" onClick={onChoose}>
              Changer le fichier
            </Button>
            <Button type="button" variant="ghost" size="sm" onClick={onRemove}>
              <X className="size-3.5" />
              Retirer
            </Button>
          </div>
        </div>
      ) : (
        <Button type="button" variant="outline" size="sm" className="w-fit" onClick={onChoose}>
          <Upload className="size-4" />
          Choisir un fichier PDF
        </Button>
      )}
    </div>
  );
}

/**
 * Reusable form for creating (and, later, editing) a parent — same shape
 * as `ChildForm`: owns its own validation (React Hook Form + Zod), the
 * caller only supplies what happens on submit/cancel and whether a
 * submission is in flight, so a future Edit page can reuse this
 * unchanged (rule 50) instead of forking a second copy.
 */
export function ParentForm({ onSubmit, onCancel, submitting, defaultValues }: ParentFormProps) {
  const {
    register,
    handleSubmit,
    formState: { errors },
  } = useForm<ParentFormValues>({
    resolver: zodResolver(parentFormSchema),
    defaultValues: defaultValues ?? parentFormDefaultValues,
  });

  // Neither document is required to submit — same optional-attachment
  // convention as `ChildForm`'s photo/certificate, which also aren't
  // mandatory to create a child. Only a source path is ever held here;
  // the file's bytes are never read into React state.
  const [identityDocumentPath, setIdentityDocumentPath] = useState<string | null>(null);
  const [authorizationDocumentPath, setAuthorizationDocumentPath] = useState<string | null>(null);

  async function handleChooseIdentityDocument() {
    const path = await selectParentDocumentFile();
    if (!path) return;
    setIdentityDocumentPath(path);
  }

  async function handleChooseAuthorizationDocument() {
    const path = await selectParentDocumentFile();
    if (!path) return;
    setAuthorizationDocumentPath(path);
  }

  return (
    <form
      onSubmit={handleSubmit((values) => onSubmit(values, identityDocumentPath, authorizationDocumentPath))}
      noValidate
      className="flex flex-col gap-5"
    >
      <Card>
        <CardHeader>
          <CardTitle>Informations du parent</CardTitle>
        </CardHeader>
        <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="first_name">Prénom *</Label>
            <Input
              id="first_name"
              placeholder="Ex. Ali"
              aria-invalid={!!errors.first_name}
              aria-describedby={errors.first_name ? "first_name-error" : undefined}
              {...register("first_name")}
            />
            <span id="first_name-error">
              <FieldError message={errors.first_name?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="last_name">Nom *</Label>
            <Input
              id="last_name"
              placeholder="Ex. Benali"
              aria-invalid={!!errors.last_name}
              aria-describedby={errors.last_name ? "last_name-error" : undefined}
              {...register("last_name")}
            />
            <span id="last_name-error">
              <FieldError message={errors.last_name?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="phone">Téléphone *</Label>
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
              placeholder="Ex. ali.benali@example.com"
              aria-invalid={!!errors.email}
              aria-describedby={errors.email ? "email-error" : undefined}
              {...register("email")}
            />
            <span id="email-error">
              <FieldError message={errors.email?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="profession">Profession</Label>
            <Input id="profession" placeholder="Ex. Ingénieur" {...register("profession")} />
          </div>

          <div className="flex flex-col gap-1.5 sm:col-span-2">
            <Label htmlFor="address">Adresse</Label>
            <Input
              id="address"
              placeholder="Ex. 12 Rue Example, Sidi Bel Abbes"
              {...register("address")}
            />
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Documents</CardTitle>
        </CardHeader>
        <CardContent className="flex flex-col gap-4">
          <ParentDocumentField
            label="Pièce d'identité"
            description="Ajoutez une copie de la pièce d'identité du parent au format PDF."
            fileName={identityDocumentPath ? fileNameFromPath(identityDocumentPath) : null}
            onChoose={handleChooseIdentityDocument}
            onRemove={() => setIdentityDocumentPath(null)}
          />

          <ParentDocumentField
            label="Autorisation"
            description="Ajoutez l'autorisation signée du parent au format PDF."
            fileName={authorizationDocumentPath ? fileNameFromPath(authorizationDocumentPath) : null}
            onChoose={handleChooseAuthorizationDocument}
            onRemove={() => setAuthorizationDocumentPath(null)}
          />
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
