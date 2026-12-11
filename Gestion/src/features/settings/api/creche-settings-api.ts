import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

import type { CrecheSettings, SaveCrecheSettingsInput } from "../types/creche-settings";

const LOGO_EXTENSIONS = ["jpg", "jpeg", "png", "webp"];

/**
 * Centralized Tauri bridge for the Crèche Settings feature (Phase
 * 10.5). UI components must never call `invoke()` directly — they go
 * through functions here instead, so the IPC contract (command name,
 * argument shape) lives in one place. Mirrors `employees-api.ts`.
 */

/** Fetches the singleton settings row, or `null` if it has never been saved yet. */
export function getCrecheSettings(): Promise<CrecheSettings | null> {
  return invoke<CrecheSettings | null>("get_creche_settings_command");
}

/** Validates and saves the crèche's general information — inserts on the very first save, overwrites on every subsequent one. */
export function saveCrecheSettings(input: SaveCrecheSettingsInput): Promise<CrecheSettings> {
  return invoke<CrecheSettings>("save_creche_settings_command", { input });
}

/**
 * Opens the native OS file picker restricted to supported image
 * formats. Returns the picked absolute path, or `null` if the user
 * cancelled — the frontend never invents or edits a filesystem path
 * itself, same convention as `children-api.ts::selectPhotoFile`.
 */
export async function selectLogoFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    filters: [{ name: "Images", extensions: LOGO_EXTENSIONS }],
  });
  return typeof selected === "string" ? selected : null;
}

/**
 * Asks the backend to decode/resize the picked source image and return
 * a small ephemeral base64 `data:` URL for preview only — reuses the
 * *existing*, already-generic `read_image_preview` command
 * (`photo_commands.rs`) directly, the same precedent
 * `employees-api.ts` already established — no new command was needed
 * for this half of the flow.
 */
export function readImagePreview(sourcePath: string): Promise<string> {
  return invoke<string>("read_image_preview", { sourcePath });
}

/** Imports and permanently attaches a logo to the (already-saved) crèche settings. */
export function importCrecheLogo(sourcePath: string): Promise<CrecheSettings> {
  return invoke<CrecheSettings>("import_creche_logo_command", { sourcePath });
}

/** Returns the already-saved logo as a base64 `data:` URL, or `null` if there is no settings row yet or it has no logo. */
export function getCrecheLogoPreview(): Promise<string | null> {
  return invoke<string | null>("get_creche_logo_preview_command");
}
