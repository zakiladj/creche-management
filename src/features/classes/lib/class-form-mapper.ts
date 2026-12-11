import type { ClassFormValues } from "../schemas/class-schema";
import type { ClassWithStats, CreateClassInput, UpdateClassInput } from "../types/class";

/** "" -> undefined, so a blank optional field isn't sent as an empty string. */
function blankToUndefined(value: string | undefined): string | undefined {
  const trimmed = value?.trim();
  return trimmed ? trimmed : undefined;
}

/**
 * Maps validated form values to the shape both `create_class` and
 * `update_class` expect. The two Rust input structs are structurally
 * identical (see `types/class.ts`), so one mapper satisfies both — same
 * reasoning as `toEmployeeMutationInput`. `capacity`/`teacher_id` stay
 * plain strings in the form (Select/number inputs both surface as
 * strings) and are converted to numbers here.
 */
export function toClassMutationInput(values: ClassFormValues): CreateClassInput & UpdateClassInput {
  return {
    teacher_id: Number(values.teacher_id),
    name: values.name.trim(),
    level: values.level.trim(),
    capacity: Number(values.capacity),
    description: blankToUndefined(values.description),
    school_year: values.school_year.trim(),
  };
}

/** Maps a loaded `ClassWithStats` to the edit form's initial values (`null` -> `""`, numbers -> strings). */
export function toClassFormValues(classItem: ClassWithStats): Partial<ClassFormValues> {
  return {
    name: classItem.name,
    level: classItem.level,
    capacity: String(classItem.capacity),
    teacher_id: String(classItem.teacher_id),
    description: classItem.description ?? "",
    school_year: classItem.school_year,
  };
}
