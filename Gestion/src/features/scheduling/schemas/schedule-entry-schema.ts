import { z } from "zod";

/**
 * Frontend validation only — a fast, French-language first check so
 * the user isn't stuck round-tripping to the backend for obvious
 * mistakes. The backend (`schedule_entry_service.rs`) remains the
 * authoritative validator and re-checks everything itself (rule 49),
 * including the two things this schema *cannot* check client-side:
 * whether the picked `employee_id` is currently `ACTIVE`, and whether
 * the time range conflicts with another entry (both require a
 * database read). Mirrors `class-schema.ts`.
 */
const ACTIVITY_NAME_MAX_LENGTH = 150;
const NOTE_MAX_LENGTH = 1000;
const TIME_PATTERN = /^([01]\d|2[0-3]):([0-5]\d)$/;

export const scheduleEntryFormSchema = z
  .object({
    class_id: z.string().trim().min(1, "Veuillez sélectionner une classe."),
    employee_id: z.string().trim().min(1, "Veuillez sélectionner un responsable."),
    activity_name: z
      .string()
      .trim()
      .min(1, "Le nom de l'activité est obligatoire.")
      .max(ACTIVITY_NAME_MAX_LENGTH, `Le nom de l'activité ne peut pas dépasser ${ACTIVITY_NAME_MAX_LENGTH} caractères.`),
    schedule_date: z.string().trim().min(1, "La date est obligatoire."),
    start_time: z.string().trim().regex(TIME_PATTERN, "Veuillez choisir une heure de début."),
    end_time: z.string().trim().regex(TIME_PATTERN, "Veuillez choisir une heure de fin."),
    note: z.string().trim().max(NOTE_MAX_LENGTH, `La note ne peut pas dépasser ${NOTE_MAX_LENGTH} caractères.`).optional(),
  })
  .refine((values) => values.start_time < values.end_time, {
    message: "L'heure de début doit être avant l'heure de fin.",
    path: ["end_time"],
  });

export type ScheduleEntryFormValues = z.infer<typeof scheduleEntryFormSchema>;

export const scheduleEntryFormDefaultValues: ScheduleEntryFormValues = {
  class_id: "",
  employee_id: "",
  activity_name: "",
  schedule_date: "",
  start_time: "",
  end_time: "",
  note: "",
};
