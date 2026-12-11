import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Loader2, Save } from "lucide-react";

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

import { useActiveTeachers } from "../hooks/use-active-teachers";
import { classFormDefaultValues, classFormSchema, type ClassFormValues } from "../schemas/class-schema";

interface ClassFormProps {
  onSubmit: (values: ClassFormValues) => void | Promise<void>;
  onCancel: () => void;
  submitting: boolean;
  /** Pre-fills the form for the Edit page; omitted (create) falls back to the empty defaults. */
  defaultValues?: Partial<ClassFormValues>;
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
 * Reusable form for creating and editing a class (Phase 10.2) — same
 * shape as `EmployeeForm`: owns its own validation (React Hook Form +
 * Zod), the caller only supplies what happens on submit/cancel and
 * whether a submission is in flight, so both `NewClassPage` and
 * `EditClassPage` reuse this unchanged (rule 50) instead of forking
 * two copies.
 *
 * `level` is a plain text `Input`, not a `Select` — the backend
 * deliberately leaves it as free `TEXT` (the request that introduced
 * this table called "Petite section"/"Moyenne section"/"Grande
 * section"/"TAHDIRI" *examples*, not a closed list, the same "examples,
 * not exhaustive" wording already used for `child_parents.relation`),
 * so a rigid `Select` here would misrepresent it as a closed enum the
 * backend doesn't actually enforce.
 *
 * The "Enseignant(e) responsable" `Select` is populated from
 * `useActiveTeachers` — **only** `employee_type: TEACHER` and
 * `status: ACTIVE` employees ever appear as options, directly
 * implementing this phase's core business rule at the UI layer (the
 * backend's `class_service::validate_teacher` remains the
 * authoritative enforcement, per rule 49 — this dropdown is a courtesy,
 * not a guarantee against, say, a teacher going inactive in another
 * browser tab mid-edit).
 *
 * **Known, disclosed limitation**: if a class's currently-assigned
 * teacher has since become `INACTIVE` (or had their `employee_type`
 * changed away from `TEACHER`), they no longer appear in this dropdown
 * on Edit — the field then shows no matching option even though the
 * form still holds their id, and re-submitting without touching this
 * field will be rejected by the backend's own `validate_teacher` check.
 * The fix (showing the currently-assigned teacher even when they've
 * since become ineligible, alongside a "replace them" prompt) is real
 * UI work this phase's scope didn't ask for — not attempted here.
 */
export function ClassForm({ onSubmit, onCancel, submitting, defaultValues }: ClassFormProps) {
  const {
    register,
    handleSubmit,
    control,
    formState: { errors },
  } = useForm<ClassFormValues>({
    resolver: zodResolver(classFormSchema),
    defaultValues: defaultValues ?? classFormDefaultValues,
  });

  const { teachers, loading: teachersLoading, error: teachersError } = useActiveTeachers();

  return (
    <form onSubmit={handleSubmit(onSubmit)} noValidate className="flex flex-col gap-5">
      <Card>
        <CardHeader>
          <CardTitle>Informations de la classe</CardTitle>
        </CardHeader>
        <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="name">Nom *</Label>
            <Input
              id="name"
              placeholder="Ex. TAHDIRI 1"
              aria-invalid={!!errors.name}
              aria-describedby={errors.name ? "name-error" : undefined}
              {...register("name")}
            />
            <span id="name-error">
              <FieldError message={errors.name?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="level">Niveau *</Label>
            <Input
              id="level"
              placeholder="Ex. Petite section, Moyenne section, TAHDIRI..."
              aria-invalid={!!errors.level}
              aria-describedby={errors.level ? "level-error" : undefined}
              {...register("level")}
            />
            <span id="level-error">
              <FieldError message={errors.level?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="capacity">Capacité *</Label>
            <Input
              id="capacity"
              type="number"
              min={1}
              inputMode="numeric"
              placeholder="Ex. 20"
              aria-invalid={!!errors.capacity}
              aria-describedby={errors.capacity ? "capacity-error" : undefined}
              {...register("capacity")}
            />
            <span id="capacity-error">
              <FieldError message={errors.capacity?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="teacher_id">Enseignant(e) responsable *</Label>
            <Controller
              control={control}
              name="teacher_id"
              render={({ field }) => (
                <Select value={field.value ?? ""} onValueChange={field.onChange}>
                  <SelectTrigger
                    id="teacher_id"
                    className="w-full"
                    aria-invalid={!!errors.teacher_id}
                    aria-describedby={errors.teacher_id ? "teacher_id-error" : undefined}
                    disabled={teachersLoading}
                  >
                    <SelectValue placeholder={teachersLoading ? "Chargement..." : "Sélectionner..."}>
                      {(raw: string) => {
                        const teacher = teachers.find((candidate) => String(candidate.id) === raw);
                        return teacher ? `${teacher.first_name} ${teacher.last_name}` : "Sélectionner...";
                      }}
                    </SelectValue>
                  </SelectTrigger>
                  <SelectContent>
                    {teachers.map((teacher) => (
                      <SelectItem key={teacher.id} value={String(teacher.id)}>
                        {teacher.first_name} {teacher.last_name}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            />
            <span id="teacher_id-error">
              <FieldError message={errors.teacher_id?.message} />
            </span>
            {teachersError ? (
              <p className="text-xs text-muted-foreground">
                Impossible de charger la liste des enseignant(e)s actif(ve)s.
              </p>
            ) : !teachersLoading && teachers.length === 0 ? (
              <p className="text-xs text-muted-foreground">
                Aucun(e) enseignant(e) actif(ve) trouvé(e). Ajoutez ou activez un employé de type "Enseignant(e)"
                avant de créer une classe.
              </p>
            ) : null}
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="school_year">Année scolaire *</Label>
            <Input
              id="school_year"
              placeholder="Ex. 2026-2027"
              aria-invalid={!!errors.school_year}
              aria-describedby={errors.school_year ? "school_year-error" : undefined}
              {...register("school_year")}
            />
            <span id="school_year-error">
              <FieldError message={errors.school_year?.message} />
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
