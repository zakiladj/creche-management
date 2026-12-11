/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/parent_document.rs and
 * src-tauri/src/services/parent_document_service.rs).
 */

export interface ParentDocument {
  id: number;
  parent_id: number;
  document_type: string;
  file_path: string;
  /** RFC3339 UTC timestamp. */
  created_at: string;
}

/**
 * Matches `CreateParentDocumentInput` in parent_document_service.rs
 * exactly. `source_path` is the raw path the native file picker
 * returned — the backend copies it into app-managed storage and decides
 * the final `file_path` itself (Step 9.6.8); the frontend never chooses
 * where the file ends up.
 */
export interface CreateParentDocumentInput {
  parent_id: number;
  document_type: string;
  source_path: string;
}

/**
 * The two document types the New Parent form currently uploads.
 * `document_type` itself stays a plain `string` on `ParentDocument`
 * above (the database column is unconstrained `TEXT`, deliberately, per
 * Step 9.3.2/9.4.2) — this narrower union exists only for type safety at
 * this specific flow's two call sites, not as a claim that the backend
 * enforces a closed set of values.
 */
export type ParentDocumentType = "identity" | "authorization";
