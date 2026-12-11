import type { CrecheSettingsFormValues } from "../schemas/creche-settings-schema";
import type { CrecheSettings, SaveCrecheSettingsInput } from "../types/creche-settings";

/** "" -> undefined, so a blank optional field isn't sent as an empty string. */
function blankToUndefined(value: string | undefined): string | undefined {
  const trimmed = value?.trim();
  return trimmed ? trimmed : undefined;
}

/** Maps validated form values to `SaveCrecheSettingsInput`'s shape — one input covers both the first save and every edit. */
export function toCrecheSettingsMutationInput(values: CrecheSettingsFormValues): SaveCrecheSettingsInput {
  return {
    name: values.name.trim(),
    address: blankToUndefined(values.address),
    phone: blankToUndefined(values.phone),
    secondary_phone: blankToUndefined(values.secondary_phone),
    email: blankToUndefined(values.email),
    registration_number: blankToUndefined(values.registration_number),
    director_name: blankToUndefined(values.director_name),
    description: blankToUndefined(values.description),
  };
}

/** Maps a loaded `CrecheSettings` to the edit form's initial values (`null` -> `""`). */
export function toCrecheSettingsFormValues(settings: CrecheSettings): Partial<CrecheSettingsFormValues> {
  return {
    name: settings.name,
    address: settings.address ?? "",
    phone: settings.phone ?? "",
    secondary_phone: settings.secondary_phone ?? "",
    email: settings.email ?? "",
    registration_number: settings.registration_number ?? "",
    director_name: settings.director_name ?? "",
    description: settings.description ?? "",
  };
}
