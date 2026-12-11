import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Loader2, Phone, Save } from "lucide-react";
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
import { Textarea } from "@/components/ui/textarea";

import { useTeachersLookup } from "@/features/classes/hooks/use-teachers-lookup";

import { ChildCertificateField } from "./child-certificate-field";
import { ChildPhotoField } from "./child-photo-field";
import { readImagePreview, selectPdfFile, selectPhotoFile } from "../api/children-api";
import { useClassesForSelection } from "../hooks/use-classes-for-selection";
import { GENDER_LABELS, STATUS_LABELS } from "../lib/child-format";
import { childFormDefaultValues, childFormSchema, type ChildFormValues } from "../schemas/child-schema";
import type { ChildStatus, Gender } from "../types/child";

const CURRENT_YEAR = new Date().getFullYear();
const BIRTH_YEAR_RANGE = { minYear: CURRENT_YEAR - 12, maxYear: CURRENT_YEAR };
const ENROLLMENT_YEAR_RANGE = { minYear: CURRENT_YEAR - 5, maxYear: CURRENT_YEAR + 1 };

interface ChildFormProps {
  /**
   * `photoSourcePath`/`certificateSourcePath` are the paths the user
   * picked via the native dialogs, or `null` if left unchanged.
   */
  onSubmit: (
    values: ChildFormValues,
    photoSourcePath: string | null,
    certificateSourcePath: string | null,
  ) => void | Promise<void>;
  onCancel: () => void;
  submitting: boolean;
  /** Pre-fills the form for editing; omitted (create) falls back to the empty-child defaults. */
  defaultValues?: Partial<ChildFormValues>;
  /** The child's already-saved photo (edit only), shown until the user picks a replacement. */
  initialPhotoPreviewUrl?: string | null;
  /** The child's already-saved certificate file name (edit only), shown until the user picks a replacement. */
  initialCertificateFileName?: string | null;
  /** Opens the already-saved certificate (edit only); omitted in create, where none exists yet. */
  onOpenCertificate?: () => void;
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

interface ClassOption {
  id: number;
  name: string;
  teacherName: string;
  availablePlaces: number;
  capacity: number;
}

/** "TAHDIRI 1 — Mme Sarah — 18/20 places", matching the spec's literal example format. */
function classOptionLabel(option: ClassOption): string {
  return `${option.name} — ${option.teacherName} — ${option.availablePlaces}/${option.capacity} places`;
}

/**
 * Reusable form for creating (and, later, editing) a child. Owns its own
 * validation (React Hook Form + Zod) and rendering; the caller only
 * supplies what happens on submit/cancel and whether a submission is
 * currently in flight, so `EditChildPage` can reuse this unchanged.
 */
export function ChildForm({
  onSubmit,
  onCancel,
  submitting,
  defaultValues,
  initialPhotoPreviewUrl = null,
  initialCertificateFileName = null,
  onOpenCertificate,
}: ChildFormProps) {
  const {
    register,
    control,
    handleSubmit,
    formState: { errors },
  } = useForm<ChildFormValues>({
    resolver: zodResolver(childFormSchema),
    defaultValues: defaultValues ?? childFormDefaultValues,
  });

  const { classes, loading: classesLoading, error: classesError } = useClassesForSelection();
  const { teachersById } = useTeachersLookup();

  // `photoSourcePath` is only set once the user picks a *new* file — it is
  // the one thing `onSubmit` needs to decide whether to call the photo
  // import command at all. `photoPreviewUrl` is purely what the avatar
  // displays, and starts at the child's already-saved photo when editing.
  const [photoSourcePath, setPhotoSourcePath] = useState<string | null>(null);
  const [photoPreviewUrl, setPhotoPreviewUrl] = useState<string | null>(initialPhotoPreviewUrl);
  const [photoLoading, setPhotoLoading] = useState(false);

  async function handleChoosePhoto() {
    const path = await selectPhotoFile();
    if (!path) return;

    setPhotoLoading(true);
    try {
      const previewUrl = await readImagePreview(path);
      setPhotoSourcePath(path);
      setPhotoPreviewUrl(previewUrl);
    } catch (error) {
      console.error("[children] read_image_preview failed:", error);
      toast.error("Impossible de lire l'image sélectionnée.");
    } finally {
      setPhotoLoading(false);
    }
  }

  /** Only ever undoes a pending, unsaved replacement — reverts to whatever was displayed before it. */
  function handleRemovePhoto() {
    setPhotoSourcePath(null);
    setPhotoPreviewUrl(initialPhotoPreviewUrl);
  }

  // Same pattern as the photo: `certificateSourcePath` is only set once a
  // *new* PDF is picked, and is the one thing `onSubmit` needs to decide
  // whether to call the certificate import command at all. No preview
  // read is needed here (unlike the photo) — the file name comes straight
  // from the picked path, and the PDF's bytes are never touched in React.
  const [certificateSourcePath, setCertificateSourcePath] = useState<string | null>(null);
  const [certificateFileName, setCertificateFileName] = useState<string | null>(
    initialCertificateFileName,
  );

  async function handleChooseCertificate() {
    const path = await selectPdfFile();
    if (!path) return;
    setCertificateSourcePath(path);
    setCertificateFileName(fileNameFromPath(path));
  }

  /** Only ever undoes a pending, unsaved replacement — reverts to whatever was displayed before it. */
  function handleRemoveCertificate() {
    setCertificateSourcePath(null);
    setCertificateFileName(initialCertificateFileName);
  }

  return (
    <form
      onSubmit={handleSubmit((values) => onSubmit(values, photoSourcePath, certificateSourcePath))}
      noValidate
      className="flex flex-col gap-5"
    >
      <ChildPhotoField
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
              placeholder="Ex. Lina"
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
            <Label htmlFor="date_of_birth-day">Date de naissance *</Label>
            <Controller
              control={control}
              name="date_of_birth"
              render={({ field }) => (
                <FrenchDateSelect
                  idPrefix="date_of_birth"
                  value={field.value}
                  onChange={field.onChange}
                  invalid={!!errors.date_of_birth}
                  {...BIRTH_YEAR_RANGE}
                />
              )}
            />
            <span id="date_of_birth-error">
              <FieldError message={errors.date_of_birth?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="gender">Sexe *</Label>
            <Controller
              control={control}
              name="gender"
              render={({ field }) => (
                <Select value={field.value ?? ""} onValueChange={field.onChange}>
                  <SelectTrigger
                    id="gender"
                    className="w-full"
                    aria-invalid={!!errors.gender}
                    aria-describedby={errors.gender ? "gender-error" : undefined}
                  >
                    <SelectValue placeholder="Sélectionner...">
                      {(raw: string) => (raw ? GENDER_LABELS[raw as Gender] : "Sélectionner...")}
                    </SelectValue>
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="MALE">{GENDER_LABELS.MALE}</SelectItem>
                    <SelectItem value="FEMALE">{GENDER_LABELS.FEMALE}</SelectItem>
                  </SelectContent>
                </Select>
              )}
            />
            <span id="gender-error">
              <FieldError message={errors.gender?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5 sm:col-span-2">
            <Label htmlFor="place_of_birth">Lieu de naissance</Label>
            <Input id="place_of_birth" placeholder="Ex. Tlemcen" {...register("place_of_birth")} />
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Contact</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="flex flex-col gap-1.5 sm:max-w-sm">
            <Label htmlFor="primary_phone">Téléphone principal</Label>
            <div className="relative">
              <Phone className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
              <Input
                id="primary_phone"
                placeholder="Ex. 0550 00 00 00"
                className="pl-8"
                aria-invalid={!!errors.primary_phone}
                aria-describedby={errors.primary_phone ? "primary_phone-error" : undefined}
                {...register("primary_phone")}
              />
            </div>
            <span id="primary_phone-error">
              <FieldError message={errors.primary_phone?.message} />
            </span>
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Inscription</CardTitle>
        </CardHeader>
        <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="enrollment_date-day">Date d'inscription *</Label>
            <Controller
              control={control}
              name="enrollment_date"
              render={({ field }) => (
                <FrenchDateSelect
                  idPrefix="enrollment_date"
                  value={field.value}
                  onChange={field.onChange}
                  invalid={!!errors.enrollment_date}
                  {...ENROLLMENT_YEAR_RANGE}
                />
              )}
            />
            <span id="enrollment_date-error">
              <FieldError message={errors.enrollment_date?.message} />
            </span>
            <p className="text-xs text-muted-foreground">
              Le numéro d'inscription sera généré automatiquement. Exemple : CRE-{CURRENT_YEAR}-0001
            </p>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="status">Statut</Label>
            <Controller
              control={control}
              name="status"
              render={({ field }) => (
                <Select value={field.value} onValueChange={field.onChange}>
                  <SelectTrigger id="status" className="w-full">
                    <SelectValue>
                      {(raw: string) => STATUS_LABELS[raw as ChildStatus] ?? raw}
                    </SelectValue>
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="ACTIVE">{STATUS_LABELS.ACTIVE}</SelectItem>
                    <SelectItem value="INACTIVE">{STATUS_LABELS.INACTIVE}</SelectItem>
                  </SelectContent>
                </Select>
              )}
            />
          </div>

          <div className="flex flex-col gap-1.5 sm:col-span-2">
            <Label htmlFor="group_name">Groupe</Label>
            <Input id="group_name" placeholder="Ex. Papillons" {...register("group_name")} />
          </div>

          <div className="flex flex-col gap-1.5 sm:col-span-2">
            <Label htmlFor="class_id">Classe</Label>
            <Controller
              control={control}
              name="class_id"
              render={({ field }) => {
                const options: ClassOption[] = classes.map((cls) => {
                  const teacher = teachersById.get(cls.teacher_id);
                  return {
                    id: cls.id,
                    name: cls.name,
                    teacherName: teacher ? `${teacher.first_name} ${teacher.last_name}` : "—",
                    availablePlaces: cls.available_places,
                    capacity: cls.capacity,
                  };
                });
                const selected = options.find((option) => String(option.id) === field.value);
                const noClassesAvailable = !classesLoading && !classesError && options.length === 0;

                return (
                  <>
                    <Select value={field.value ?? "NONE"} onValueChange={field.onChange}>
                      <SelectTrigger id="class_id" className="w-full" disabled={classesLoading || noClassesAvailable}>
                        <SelectValue
                          placeholder={
                            classesLoading
                              ? "Chargement..."
                              : noClassesAvailable
                                ? "Aucune classe disponible"
                                : "Aucune classe"
                          }
                        >
                          {(raw: string) => {
                            if (noClassesAvailable) return "Aucune classe disponible";
                            if (!raw || raw === "NONE") return "Aucune classe";
                            const option = options.find((candidate) => String(candidate.id) === raw);
                            return option ? classOptionLabel(option) : "Aucune classe";
                          }}
                        </SelectValue>
                      </SelectTrigger>
                      <SelectContent>
                        <SelectItem value="NONE">Aucune classe</SelectItem>
                        {options.map((option) => (
                          <SelectItem
                            key={option.id}
                            value={String(option.id)}
                            disabled={option.availablePlaces <= 0 && String(option.id) !== field.value}
                          >
                            {classOptionLabel(option)}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                    {selected ? (
                      selected.availablePlaces > 0 ? (
                        <p className="text-xs text-success">
                          ✅ Places disponibles : {selected.availablePlaces}
                        </p>
                      ) : (
                        <p className="text-xs text-destructive">
                          🔴 Classe complète ({selected.capacity}/{selected.capacity})
                        </p>
                      )
                    ) : null}
                  </>
                );
              }}
            />
            {classesError ? (
              <p className="text-xs text-muted-foreground">Impossible de charger la liste des classes.</p>
            ) : !classesLoading && classes.length === 0 ? (
              <p className="text-xs text-muted-foreground">Aucune classe disponible</p>
            ) : null}
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Informations médicales</CardTitle>
        </CardHeader>
        <CardContent className="flex flex-col gap-4">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="allergies">Allergies</Label>
            <Textarea
              id="allergies"
              rows={3}
              placeholder="Ex. Aucune allergie connue"
              aria-invalid={!!errors.allergies}
              aria-describedby={errors.allergies ? "allergies-error" : undefined}
              {...register("allergies")}
            />
            <span id="allergies-error">
              <FieldError message={errors.allergies?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="medical_notes">Notes médicales</Label>
            <Textarea
              id="medical_notes"
              rows={4}
              placeholder="Ex. Traitement, recommandations ou informations importantes..."
              aria-invalid={!!errors.medical_notes}
              aria-describedby={errors.medical_notes ? "medical_notes-error" : undefined}
              {...register("medical_notes")}
            />
            <span id="medical_notes-error">
              <FieldError message={errors.medical_notes?.message} />
            </span>
          </div>

          <ChildCertificateField
            displayFileName={certificateFileName}
            hasPendingSelection={certificateSourcePath !== null}
            canOpen={certificateSourcePath === null && !!onOpenCertificate && !!initialCertificateFileName}
            onChoose={handleChooseCertificate}
            onRemove={handleRemoveCertificate}
            onOpen={onOpenCertificate}
          />

          <p className="text-xs text-muted-foreground">
            Ces informations sont réservées au suivi de l'enfant.
          </p>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Informations supplémentaires</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="notes">Notes</Label>
            <Textarea
              id="notes"
              rows={4}
              aria-invalid={!!errors.notes}
              aria-describedby={errors.notes ? "notes-error" : undefined}
              {...register("notes")}
            />
            <span id="notes-error">
              <FieldError message={errors.notes?.message} />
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
