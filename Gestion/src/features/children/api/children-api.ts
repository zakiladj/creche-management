import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

import type {
  Child,
  ChildrenListParams,
  CreateChildInput,
  PagedResult,
  UpdateChildInput,
} from "../types/child";

const PHOTO_EXTENSIONS = ["jpg", "jpeg", "png", "webp"];
const PDF_EXTENSIONS = ["pdf"];

/**
 * Centralized Tauri bridge for the Children feature. UI components must
 * never call `invoke()` directly — they go through functions here instead,
 * so the IPC contract (command name, argument shape) lives in one place.
 */
export function listChildren(
  params: ChildrenListParams,
): Promise<PagedResult<Child>> {
  return invoke<PagedResult<Child>>("list_children", { input: params });
}

/** Calls the existing `create_child` command; the backend generates `registration_number`. */
export function createChild(input: CreateChildInput): Promise<Child> {
  return invoke<Child>("create_child", { input });
}

/** Fetches a single child by id. Rejects with `{ kind: "NotFound", ... }` if it does not exist. */
export function getChild(id: number): Promise<Child> {
  return invoke<Child>("get_child", { id });
}

/** Calls the existing `update_child` command; `registration_number` never changes. */
export function updateChild(id: number, input: UpdateChildInput): Promise<Child> {
  return invoke<Child>("update_child", { id, input });
}

/**
 * Assigns a child to a class (Phase 10.3). The backend rejects this if
 * the class is already full or does not exist — never call this from a
 * dropdown option that a class's own capacity has already disabled,
 * but always handle the rejection too (rule 49).
 */
export function assignChildToClass(childId: number, classId: number): Promise<Child> {
  return invoke<Child>("assign_child_to_class", { childId, classId });
}

/** Clears a child's class assignment. Always succeeds if the child exists — freeing a spot needs no capacity check. */
export function removeChildFromClass(childId: number): Promise<Child> {
  return invoke<Child>("remove_child_from_class", { childId });
}

/** Every child currently assigned to `classId`, ordered by last name — backs the Class Detail page's roster. */
export function listChildrenByClass(classId: number): Promise<Child[]> {
  return invoke<Child[]>("list_children_by_class", { classId });
}

/**
 * Opens the native OS file picker restricted to supported image formats.
 * Returns the picked absolute path, or `null` if the user cancelled — this
 * is the only source of a "source path" anywhere in the app; the frontend
 * never invents or edits a filesystem path itself.
 */
export async function selectPhotoFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    filters: [{ name: "Images", extensions: PHOTO_EXTENSIONS }],
  });
  return typeof selected === "string" ? selected : null;
}

/**
 * Asks the backend to decode/resize the picked source image and return a
 * small ephemeral base64 `data:` URL for preview only — never persisted,
 * never sent back to any command as-is.
 */
export function readImagePreview(sourcePath: string): Promise<string> {
  return invoke<string>("read_image_preview", { sourcePath });
}

/**
 * Attaches a photo to an already-created child. The backend controls the
 * final storage path entirely — this call only supplies the child id and
 * the source path the user picked.
 */
export function importChildPhoto(childId: number, sourcePath: string): Promise<Child> {
  return invoke<Child>("import_child_photo", { childId, sourcePath });
}

/**
 * Returns the already-saved profile photo for a child as a base64 `data:`
 * URL, or `null` if that child has no photo. Child-scoped only — this
 * command cannot be used to read an arbitrary file; it always resolves the
 * path from `children.photo_path` for the given id, server-side.
 */
export function getChildPhotoPreview(childId: number): Promise<string | null> {
  return invoke<string | null>("get_child_photo_preview", { childId });
}

/**
 * Opens the native OS file picker restricted to PDF files. Returns the
 * picked absolute path, or `null` if the user cancelled — the frontend
 * only ever holds this source path temporarily, never the file's bytes.
 */
export async function selectPdfFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    filters: [{ name: "PDF", extensions: PDF_EXTENSIONS }],
  });
  return typeof selected === "string" ? selected : null;
}

/**
 * Attaches a medical certificate PDF to an already-created child. The
 * backend controls the final storage path entirely (a path relative to
 * the app-local data directory) — this call only supplies the child id
 * and the source path the user picked.
 */
export function importChildMedicalCertificate(childId: number, sourcePath: string): Promise<Child> {
  return invoke<Child>("import_child_medical_certificate", { childId, sourcePath });
}

/**
 * Opens a child's saved medical certificate with the OS's default PDF
 * viewer. Child-scoped only — the frontend never supplies a path, only a
 * `child_id`; the backend resolves and validates the file server-side.
 */
export function openChildMedicalCertificate(childId: number): Promise<void> {
  return invoke<void>("open_child_medical_certificate", { childId });
}

/** Lets the user save a copy of the child's uploaded medical certificate via a native Save As dialog. */
export function saveMedicalCertificateAs(childId: number): Promise<void> {
  return invoke<void>("save_medical_certificate_as", { childId });
}

/**
 * (Re)generates the real A4 "Attestation d'inscription" PDF from the
 * child's current data and opens it with the OS's default PDF viewer.
 * Child-scoped only — the frontend never supplies or sees the generated
 * file's path.
 */
export function openChildAttestation(childId: number): Promise<void> {
  return invoke<void>("open_child_attestation", { childId });
}

/** Regenerates the attestation PDF, then lets the user save a copy via a native Save As dialog. */
export function saveAttestationAs(childId: number): Promise<void> {
  return invoke<void>("save_attestation_as", { childId });
}

/**
 * (Re)generates the real two-page (front/back) child card PDF, at the
 * exact printable card size, and opens it with the OS's default PDF
 * viewer.
 */
export function openChildCard(childId: number): Promise<void> {
  return invoke<void>("open_child_card", { childId });
}

/** Regenerates the child card PDF, then lets the user save a copy via a native Save As dialog. */
export function saveChildCardAs(childId: number): Promise<void> {
  return invoke<void>("save_child_card_as", { childId });
}
