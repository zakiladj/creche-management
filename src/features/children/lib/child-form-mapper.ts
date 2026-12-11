import type { ChildFormValues } from "../schemas/child-schema";
import type { Child, CreateChildInput, UpdateChildInput } from "../types/child";

/** "" -> undefined, so blank optional fields aren't sent as empty strings. */
function blankToUndefined(value: string | undefined): string | undefined {
  const trimmed = value?.trim();
  return trimmed ? trimmed : undefined;
}

/**
 * Maps validated form values to the shape both `create_child` and
 * `update_child` expect. The two Rust input structs are structurally
 * identical except `status` (optional on create, required on update) —
 * since the form always supplies a status, one mapper satisfies both.
 */
export function toChildMutationInput(values: ChildFormValues): CreateChildInput & UpdateChildInput {
  return {
    first_name: values.first_name.trim(),
    last_name: values.last_name.trim(),
    date_of_birth: values.date_of_birth,
    gender: values.gender,
    place_of_birth: blankToUndefined(values.place_of_birth),
    enrollment_date: values.enrollment_date,
    group_name: blankToUndefined(values.group_name),
    status: values.status,
    notes: blankToUndefined(values.notes),
    primary_phone: blankToUndefined(values.primary_phone),
    allergies: blankToUndefined(values.allergies),
    medical_notes: blankToUndefined(values.medical_notes),
    class_id: values.class_id && values.class_id !== "NONE" ? Number(values.class_id) : undefined,
  };
}

/** Maps a loaded `Child` to the edit form's initial values (`null` -> `""`). */
export function toChildFormValues(child: Child): Partial<ChildFormValues> {
  return {
    first_name: child.first_name,
    last_name: child.last_name,
    date_of_birth: child.date_of_birth,
    gender: child.gender,
    place_of_birth: child.place_of_birth ?? "",
    enrollment_date: child.enrollment_date,
    group_name: child.group_name ?? "",
    // The form only offers ACTIVE/INACTIVE (Archive is not implemented yet),
    // so anything else narrows to ACTIVE — no archived child can exist yet.
    status: child.status === "INACTIVE" ? "INACTIVE" : "ACTIVE",
    notes: child.notes ?? "",
    primary_phone: child.primary_phone ?? "",
    allergies: child.allergies ?? "",
    medical_notes: child.medical_notes ?? "",
    class_id: child.class_id !== null ? String(child.class_id) : "NONE",
  };
}
