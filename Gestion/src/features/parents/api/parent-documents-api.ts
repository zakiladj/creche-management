import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

import type { CreateParentDocumentInput, ParentDocument } from "../types/parent-document";

const PDF_EXTENSIONS = ["pdf"];

/**
 * Centralized Tauri bridge for Parent documents. UI components must
 * never call `invoke()` directly — same rule as `parents-api.ts`.
 */
export function createParentDocument(input: CreateParentDocumentInput): Promise<ParentDocument> {
  return invoke<ParentDocument>("create_parent_document_command", { input });
}

/** Every document currently attached to one parent. */
export function getParentDocuments(parentId: number): Promise<ParentDocument[]> {
  return invoke<ParentDocument[]>("get_parent_documents_command", { parentId });
}

/** Fetches one document by id. Resolves to `null` if it does not exist (see `parent_document_service::get_document_by_id`). */
export function getParentDocumentById(documentId: number): Promise<ParentDocument | null> {
  return invoke<ParentDocument | null>("get_parent_document_by_id_command", { documentId });
}

export function deleteParentDocument(documentId: number): Promise<void> {
  return invoke<void>("delete_parent_document_command", { documentId });
}

/**
 * Opens the native OS file picker restricted to PDF files, mirroring
 * `selectPdfFile` in `children-api.ts` (the closest existing analogue —
 * a single administrative document per entity, like the medical
 * certificate). Returns the picked absolute path, or `null` if
 * cancelled.
 *
 * This function only ever returns a *source* path, exactly like every
 * other file picker in this app — as of Step 9.6.8, the backend command
 * this path is sent to (`create_parent_document_command` →
 * `parent_document_service::create_parent_document`) copies the file
 * into app-managed storage and records its own path, resolving the
 * Known Issue this used to introduce (see PROJECT_STATUS.md).
 */
export async function selectParentDocumentFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    filters: [{ name: "PDF", extensions: PDF_EXTENSIONS }],
  });
  return typeof selected === "string" ? selected : null;
}

/**
 * Opens a parent document with the OS's own default viewer — PDF, image,
 * or whatever else the OS can handle — via the `document_id`-scoped
 * `open_parent_document_command`, which resolves the file's location
 * from SQLite server-side, exactly like `open_child_medical_certificate`
 * does for children. As of Step 9.6.8 this is a real backend command
 * (resolving former Known Issue #7); the frontend never supplies a raw
 * filesystem path here, only the document's `id`.
 */
export function openParentDocument(documentId: number): Promise<void> {
  return invoke<void>("open_parent_document_command", { documentId });
}
