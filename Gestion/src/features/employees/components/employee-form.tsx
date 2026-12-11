import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Loader2, Save } from "lucide-react";
import { toast } from "sonner";

import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

import { readEmployeeImagePreview, selectEmployeePdfFile, selectEmployeePhotoFile } from "../api/employees-api";
import { EmployeeDocumentField } from "./employee-document-field";
import { EmployeePhotoField } from "./employee-photo-field";
import { EMPLOYEE_STATUS_LABELS, EMPLOYEE_TYPE_LABELS } from "../lib/employee-format";
import {
  EMPLOYEE_STATUSES,
  EMPLOYEE_TYPES,
  employeeFormDefaultValues,
  employeeFormSchema,
  type EmployeeFormValues,
} from "../schemas/employee-schema";
import type { EmployeeStatus, EmployeeType } from "../types/employee";

const CURRENT_YEAR = new Date().getFullYear();
const HIRE_YEAR_RANGE = { minYear: CURRENT_YEAR - 40, maxYear: CURRENT_YEAR + 1 };

interface EmployeeFormProps {
  /**
   * `photoSourcePath`/`identityDocumentSourcePath`/`diplomaSourcePath`
   * are the paths the user picked via the native dialogs, or `null` if
   * left unchanged — same "extra params alongside the validated form
   * values" shape as `ChildFormProps.onSubmit`.
   */
  onSubmit: (
    values: EmployeeFormValues,
    photoSourcePath: string | null,
    identityDocumentSourcePath: string | null,
    diplomaSourcePath: string | null,
  ) => void | Promise<void>;
  onCancel: () => void;
  submitting: boolean;
  /** Pre-fills the form for the Edit page; omitted (create) falls back to the empty defaults. */
  defaultValues?: Partial<EmployeeFormValues>;
  /** The employee's already-saved photo (edit only), shown until the user picks a replacement. */
  initialPhotoPreviewUrl?: string | null;
  /** The employee's already-saved identity document file name (edit only). */
  initialIdentityDocumentFileName?: string | null;
  /** The employee's already-saved diploma file name (edit only). */
  initialDiplomaFileName?: string | null;
  /** Opens the already-saved identity document (edit only); omitted in create, where none exists yet. */
  onOpenIdentityDocument?: () => void;
  /** Opens the already-saved diploma (edit only). */
  onOpenDiploma?: () => void;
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

/**
 * Reusable form for creating and editing an employee (Phase 10.1.1) —
 * same shape as `ChildForm`/`ParentForm`: owns its own validation
 * (React Hook Form + Zod), the caller only supplies what happens on
 * submit/cancel and whether a submission is in flight, so both
 * `NewEmployeePage` and `EditEmployeePage` reuse this unchanged
 * (rule 50) instead of forking two copies. Four sections: Photo,
 * Informations personnelles, Informations professionnelles, Documents.
 */
export function EmployeeForm({
  onSubmit,
  onCancel,
  submitting,
  defaultValues,
  initialPhotoPreviewUrl = null,
  initialIdentityDocumentFileName = null,
  initialDiplomaFileName = null,
  onOpenIdentityDocument,
  onOpenDiploma,
}: EmployeeFormProps) {
  const {
    register,
    handleSubmit,
    control,
    formState: { errors },
  } = useForm<EmployeeFormValues>({
    resolver: zodResolver(employeeFormSchema),
    defaultValues: defaultValues ?? employeeFormDefaultValues,
  });

  // Same pattern as `ChildForm`'s photo handling: `photoSourcePath` is
  // only set once the user picks a *new* file — it is the one thing
  // `onSubmit` needs to decide whether to call the photo import command
  // at all. `photoPreviewUrl` is purely what the avatar displays, and
  // starts at the employee's already-saved photo when editing.
  const [photoSourcePath, setPhotoSourcePath] = useState<string | null>(null);
  const [photoPreviewUrl, setPhotoPreviewUrl] = useState<string | null>(initialPhotoPreviewUrl);
  const [photoLoading, setPhotoLoading] = useState(false);

  async function handleChoosePhoto() {
    const path = await selectEmployeePhotoFile();
    if (!path) return;

    setPhotoLoading(true);
    try {
      const previewUrl = await readEmployeeImagePreview(path);
      setPhotoSourcePath(path);
      setPhotoPreviewUrl(previewUrl);
    } catch (error) {
      console.error("[employees] read_image_preview failed:", error);
      toast.error("Impossible de lire l'image sélectionnée.");
    } finally {
      setPhotoLoading(false);
    }
  }

  function handleRemovePhoto() {
    setPhotoSourcePath(null);
    setPhotoPreviewUrl(initialPhotoPreviewUrl);
  }

  // Same pattern as `ChildForm`'s certificate handling, applied twice
  // (identity document, diploma) — no preview read is needed, the file
  // name comes straight from the picked path.
  const [identityDocumentSourcePath, setIdentityDocumentSourcePath] = useState<string | null>(null);
  const [identityDocumentFileName, setIdentityDocumentFileName] = useState<string | null>(
    initialIdentityDocumentFileName,
  );

  async function handleChooseIdentityDocument() {
    const path = await selectEmployeePdfFile();
    if (!path) return;
    setIdentityDocumentSourcePath(path);
    setIdentityDocumentFileName(fileNameFromPath(path));
  }

  function handleRemoveIdentityDocument() {
    setIdentityDocumentSourcePath(null);
    setIdentityDocumentFileName(initialIdentityDocumentFileName);
  }

  const [diplomaSourcePath, setDiplomaSourcePath] = useState<string | null>(null);
  const [diplomaFileName, setDiplomaFileName] = useState<string | null>(initialDiplomaFileName);

  async function handleChooseDiploma() {
    const path = await selectEmployeePdfFile();
    if (!path) return;
    setDiplomaSourcePath(path);
    setDiplomaFileName(fileNameFromPath(path));
  }

  function handleRemoveDiploma() {
    setDiplomaSourcePath(null);
    setDiplomaFileName(initialDiplomaFileName);
  }

  return (
    <form
      onSubmit={handleSubmit((values) =>
        onSubmit(values, photoSourcePath, identityDocumentSourcePath, diplomaSourcePath),
      )}
      noValidate
      className="flex flex-col gap-5"
    >
      <EmployeePhotoField
        previewUrl={photoPreviewUrl}
        loading={photoLoading}
        hasPendingSelection={photoSourcePath !== null}
        onChoose={handleChoosePhoto}
        onRemove={handleRemovePhoto}
      />

      <Card>
        <CardHeader>
          <CardTitle>Informations personnelles</CardTitle>
        </CardHeader>
        <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="first_name">Prénom *</Label>
            <Input
              id="first_name"
              placeholder="Ex. Sara"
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
              placeholder="Ex. sara.benali@example.com"
              aria-invalid={!!errors.email}
              aria-describedby={errors.email ? "email-error" : undefined}
              {...register("email")}
            />
            <span id="email-error">
              <FieldError message={errors.email?.message} />
            </span>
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
          <CardTitle>Informations professionnelles</CardTitle>
        </CardHeader>
        <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="employee_type">Type d'employé *</Label>
            <Controller
              control={control}
              name="employee_type"
              render={({ field }) => (
                <Select value={field.value ?? ""} onValueChange={field.onChange}>
                  <SelectTrigger
                    id="employee_type"
                    className="w-full"
                    aria-invalid={!!errors.employee_type}
                    aria-describedby={errors.employee_type ? "employee_type-error" : undefined}
                  >
                    <SelectValue placeholder="Sélectionner...">
                      {(raw: string) => (raw ? EMPLOYEE_TYPE_LABELS[raw as EmployeeType] : "Sélectionner...")}
                    </SelectValue>
                  </SelectTrigger>
                  <SelectContent>
                    {EMPLOYEE_TYPES.map((type) => (
                      <SelectItem key={type} value={type}>
                        {EMPLOYEE_TYPE_LABELS[type]}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            />
            <span id="employee_type-error">
              <FieldError message={errors.employee_type?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="status">Statut *</Label>
            <Controller
              control={control}
              name="status"
              render={({ field }) => (
                <Select value={field.value ?? ""} onValueChange={field.onChange}>
                  <SelectTrigger
                    id="status"
                    className="w-full"
                    aria-invalid={!!errors.status}
                    aria-describedby={errors.status ? "status-error" : undefined}
                  >
                    <SelectValue placeholder="Sélectionner...">
                      {(raw: string) => (raw ? EMPLOYEE_STATUS_LABELS[raw as EmployeeStatus] : "Sélectionner...")}
                    </SelectValue>
                  </SelectTrigger>
                  <SelectContent>
                    {EMPLOYEE_STATUSES.map((status) => (
                      <SelectItem key={status} value={status}>
                        {EMPLOYEE_STATUS_LABELS[status]}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            />
            <span id="status-error">
              <FieldError message={errors.status?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="level">Niveau</Label>
            <Input id="level" placeholder="Ex. Senior" {...register("level")} />
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="salary">Salaire</Label>
            <Input
              id="salary"
              inputMode="decimal"
              placeholder="Ex. 45000"
              aria-invalid={!!errors.salary}
              aria-describedby={errors.salary ? "salary-error" : undefined}
              {...register("salary")}
            />
            <span id="salary-error">
              <FieldError message={errors.salary?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="hire_date-day">Date d'embauche</Label>
            <Controller
              control={control}
              name="hire_date"
              render={({ field }) => (
                <FrenchDateSelect
                  idPrefix="hire_date"
                  value={field.value ?? ""}
                  onChange={field.onChange}
                  invalid={!!errors.hire_date}
                  {...HIRE_YEAR_RANGE}
                />
              )}
            />
            <span id="hire_date-error">
              <FieldError message={errors.hire_date?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="barcode_code">Code-barres</Label>
            <Input id="barcode_code" placeholder="Ex. BADGE-001" {...register("barcode_code")} />
            <span id="barcode_code-error">
              <FieldError message={errors.barcode_code?.message} />
            </span>
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Documents</CardTitle>
        </CardHeader>
        <CardContent className="flex flex-col gap-4">
          <EmployeeDocumentField
            label="Pièce d'identité"
            description="Ajoutez une copie de la pièce d'identité de l'employé au format PDF."
            displayFileName={
              identityDocumentSourcePath ? fileNameFromPath(identityDocumentSourcePath) : identityDocumentFileName
            }
            hasPendingSelection={identityDocumentSourcePath !== null}
            canOpen={identityDocumentSourcePath === null && !!onOpenIdentityDocument && !!initialIdentityDocumentFileName}
            onChoose={handleChooseIdentityDocument}
            onRemove={handleRemoveIdentityDocument}
            onOpen={onOpenIdentityDocument}
          />

          <EmployeeDocumentField
            label="Diplôme"
            description="Ajoutez le diplôme de l'employé au format PDF."
            displayFileName={diplomaSourcePath ? fileNameFromPath(diplomaSourcePath) : diplomaFileName}
            hasPendingSelection={diplomaSourcePath !== null}
            canOpen={diplomaSourcePath === null && !!onOpenDiploma && !!initialDiplomaFileName}
            onChoose={handleChooseDiploma}
            onRemove={handleRemoveDiploma}
            onOpen={onOpenDiploma}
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
