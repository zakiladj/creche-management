import { useEffect } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Loader2, Save } from "lucide-react";
import { toast } from "sonner";

import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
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

import { FrenchTimeSelect } from "./french-time-select";
import { useClassesForSelection } from "../hooks/use-classes-for-selection";
import { useCreateScheduleEntry } from "../hooks/use-create-schedule-entry";
import { useEmployeesForSelection } from "../hooks/use-employees-for-selection";
import { useUpdateScheduleEntry } from "../hooks/use-update-schedule-entry";
import { toScheduleErrorMessage } from "../lib/schedule-format";
import { scheduleEntryFormDefaultValues, scheduleEntryFormSchema, type ScheduleEntryFormValues } from "../schemas/schedule-entry-schema";
import type { ScheduleEntryRow } from "../types/schedule";

const CURRENT_YEAR = new Date().getFullYear();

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

interface ScheduleEntryFormDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** The entry being edited, or `null` for a fresh creation. */
  entry: ScheduleEntryRow | null;
  /** Pre-fills the date for a fresh entry created from a specific day's "+" button — ignored when `entry` is set. */
  defaultDate?: string;
  /** Called once the entry has been created/updated, so the caller can re-fetch the week (rule 54). */
  onSaved: () => void;
}

/**
 * Create/Edit dialog for one schedule entry — React Hook Form + Zod
 * (rule 48), the same `Controller`-wired `Select`/`FrenchDateSelect`
 * pattern `ClassForm`/`EmployeeForm` already established, packaged in
 * a `Dialog` shell the way `MarkAttendanceDialog` already does for a
 * smaller, controlled-state form. Both Create and Edit share this one
 * component (rule 50): `entry` present switches it into "Modifier"
 * mode and pre-fills every field, `entry: null` is "Ajouter".
 *
 * The two business rules this form *cannot* check client-side —
 * whether the picked `employee_id` is currently `ACTIVE`, and whether
 * the time range conflicts with another entry — are left to the
 * backend (rule 49); its exact validation message is shown via
 * `toScheduleErrorMessage`, including the two French conflict
 * messages this phase's own spec named.
 */
export function ScheduleEntryFormDialog({ open, onOpenChange, entry, defaultDate, onSaved }: ScheduleEntryFormDialogProps) {
  const isEditing = entry !== null;

  const {
    register,
    handleSubmit,
    control,
    reset,
    formState: { errors },
  } = useForm<ScheduleEntryFormValues>({
    resolver: zodResolver(scheduleEntryFormSchema),
    defaultValues: scheduleEntryFormDefaultValues,
  });

  const { classes, loading: classesLoading, error: classesError } = useClassesForSelection();
  const { employees, loading: employeesLoading, error: employeesError } = useEmployeesForSelection();
  const { createEntry, loading: creating } = useCreateScheduleEntry();
  const { updateEntry, loading: updating } = useUpdateScheduleEntry();
  const submitting = creating || updating;

  useEffect(() => {
    if (!open) return;
    reset(
      entry
        ? {
            class_id: String(entry.class_id),
            employee_id: String(entry.employee_id),
            activity_name: entry.activity_name,
            schedule_date: entry.schedule_date,
            start_time: entry.start_time,
            end_time: entry.end_time,
            note: entry.note ?? "",
          }
        : { ...scheduleEntryFormDefaultValues, schedule_date: defaultDate ?? "" },
    );
  }, [open, entry, defaultDate, reset]);

  async function onSubmit(values: ScheduleEntryFormValues) {
    const input = {
      class_id: Number(values.class_id),
      employee_id: Number(values.employee_id),
      activity_name: values.activity_name,
      schedule_date: values.schedule_date,
      start_time: values.start_time,
      end_time: values.end_time,
      note: values.note?.trim() || undefined,
    };

    try {
      if (isEditing) {
        await updateEntry(entry.id, input);
        toast.success("Activité modifiée avec succès.");
      } else {
        await createEntry(input);
        toast.success("Activité ajoutée avec succès.");
      }
      onOpenChange(false);
      onSaved();
    } catch (err) {
      console.error("[scheduling] schedule entry save failed:", err);
      toast.error(toScheduleErrorMessage(err));
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{isEditing ? "Modifier l'activité" : "Ajouter une activité"}</DialogTitle>
          <DialogDescription>
            {isEditing ? "Ajustez les informations de cette activité." : "Planifiez une nouvelle activité pour une classe."}
          </DialogDescription>
        </DialogHeader>

        <form onSubmit={handleSubmit(onSubmit)} noValidate className="flex flex-col gap-4">
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="schedule-class_id">Classe *</Label>
              <Controller
                control={control}
                name="class_id"
                render={({ field }) => (
                  <Select value={field.value} onValueChange={field.onChange}>
                    <SelectTrigger id="schedule-class_id" className="w-full" aria-invalid={!!errors.class_id} disabled={classesLoading}>
                      <SelectValue placeholder={classesLoading ? "Chargement..." : "Sélectionner..."}>
                        {(raw: string) => classes.find((candidate) => String(candidate.id) === raw)?.name ?? "Sélectionner..."}
                      </SelectValue>
                    </SelectTrigger>
                    <SelectContent>
                      {classes.map((klass) => (
                        <SelectItem key={klass.id} value={String(klass.id)}>
                          {klass.name}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                )}
              />
              <FieldError message={errors.class_id?.message} />
              {classesError ? <p className="text-xs text-muted-foreground">Impossible de charger les classes.</p> : null}
            </div>

            <div className="flex flex-col gap-1.5">
              <Label htmlFor="schedule-employee_id">Responsable *</Label>
              <Controller
                control={control}
                name="employee_id"
                render={({ field }) => (
                  <Select value={field.value} onValueChange={field.onChange}>
                    <SelectTrigger id="schedule-employee_id" className="w-full" aria-invalid={!!errors.employee_id} disabled={employeesLoading}>
                      <SelectValue placeholder={employeesLoading ? "Chargement..." : "Sélectionner..."}>
                        {(raw: string) => {
                          const employee = employees.find((candidate) => String(candidate.id) === raw);
                          return employee ? `${employee.first_name} ${employee.last_name}` : "Sélectionner...";
                        }}
                      </SelectValue>
                    </SelectTrigger>
                    <SelectContent>
                      {employees.map((employee) => (
                        <SelectItem key={employee.id} value={String(employee.id)}>
                          {employee.first_name} {employee.last_name}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                )}
              />
              <FieldError message={errors.employee_id?.message} />
              {employeesError ? <p className="text-xs text-muted-foreground">Impossible de charger les employés.</p> : null}
            </div>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="schedule-activity_name">Activité *</Label>
            <Input id="schedule-activity_name" placeholder="Ex. Dessin, Sport, Sieste..." aria-invalid={!!errors.activity_name} {...register("activity_name")} />
            <FieldError message={errors.activity_name?.message} />
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="schedule-date-day">Date *</Label>
            <Controller
              control={control}
              name="schedule_date"
              render={({ field }) => (
                <FrenchDateSelect idPrefix="schedule-date" value={field.value} onChange={field.onChange} minYear={CURRENT_YEAR - 2} maxYear={CURRENT_YEAR + 2} invalid={!!errors.schedule_date} />
              )}
            />
            <FieldError message={errors.schedule_date?.message} />
          </div>

          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="schedule-start_time-hour">Heure de début *</Label>
              <Controller
                control={control}
                name="start_time"
                render={({ field }) => <FrenchTimeSelect idPrefix="schedule-start_time" value={field.value} onChange={field.onChange} invalid={!!errors.start_time} />}
              />
              <FieldError message={errors.start_time?.message} />
            </div>

            <div className="flex flex-col gap-1.5">
              <Label htmlFor="schedule-end_time-hour">Heure de fin *</Label>
              <Controller
                control={control}
                name="end_time"
                render={({ field }) => <FrenchTimeSelect idPrefix="schedule-end_time" value={field.value} onChange={field.onChange} invalid={!!errors.end_time} />}
              />
              <FieldError message={errors.end_time?.message} />
            </div>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="schedule-note">Note (optionnel)</Label>
            <Textarea id="schedule-note" rows={2} placeholder="Ex. Prévoir du matériel supplémentaire..." {...register("note")} />
            <FieldError message={errors.note?.message} />
          </div>

          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => onOpenChange(false)} disabled={submitting}>
              Annuler
            </Button>
            <Button type="submit" disabled={submitting}>
              {submitting ? <Loader2 className="size-3.5 animate-spin" /> : <Save className="size-3.5" />}
              Enregistrer
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
