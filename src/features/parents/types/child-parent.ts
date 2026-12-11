/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/child_parent.rs and
 * src-tauri/src/services/child_parent_service.rs). Backend-complete
 * since Step 9.4.3/9.5.3; this is the first frontend module built on
 * top of it (Step 9.7.1).
 */

export interface ChildParent {
  id: number;
  child_id: number;
  parent_id: number;
  relation: string;
  /** RFC3339 UTC timestamp. */
  created_at: string;
}

/** Matches `AddParentToChildInput` in child_parent_service.rs exactly. */
export interface AddParentToChildInput {
  child_id: number;
  parent_id: number;
  relation: string;
}

/**
 * The two relations the Child Profile's "Ajouter le père"/"Ajouter la
 * mère" flow currently creates. `relation` itself stays a plain
 * `string` on `ChildParent` above (the database column is unconstrained
 * `TEXT`, deliberately — see migration 0004/`child_parent_repository.rs`)
 * — this narrower union exists only for type safety at this specific
 * flow's call sites, not as a claim that the backend enforces a closed
 * set of values.
 */
export type ParentRelation = "Father" | "Mother";
