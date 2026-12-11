import type { ParentFormValues } from "../schemas/parent-schema";
import type { CreateParentInput, Parent, UpdateParentInput } from "../types/parent";

/** "" -> undefined, so blank optional fields aren't sent as empty strings. */
function blankToUndefined(value: string | undefined): string | undefined {
  const trimmed = value?.trim();
  return trimmed ? trimmed : undefined;
}

/**
 * Maps validated form values to the shape both `create_parent` and
 * `update_parent` expect. The two Rust input structs are structurally
 * identical (see `types/parent.ts`), so one mapper satisfies both — same
 * reasoning as `toChildMutationInput` in the Children feature.
 */
export function toParentMutationInput(values: ParentFormValues): CreateParentInput & UpdateParentInput {
  return {
    first_name: values.first_name.trim(),
    last_name: values.last_name.trim(),
    phone: values.phone.trim(),
    secondary_phone: blankToUndefined(values.secondary_phone),
    email: blankToUndefined(values.email),
    address: blankToUndefined(values.address),
    profession: blankToUndefined(values.profession),
  };
}

/** Maps a loaded `Parent` to the edit form's initial values (`null` -> `""`). */
export function toParentFormValues(parent: Parent): Partial<ParentFormValues> {
  return {
    first_name: parent.first_name,
    last_name: parent.last_name,
    phone: parent.phone,
    secondary_phone: parent.secondary_phone ?? "",
    email: parent.email ?? "",
    address: parent.address ?? "",
    profession: parent.profession ?? "",
  };
}
