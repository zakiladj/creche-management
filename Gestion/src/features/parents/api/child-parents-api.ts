import { invoke } from "@tauri-apps/api/core";

import type { AddParentToChildInput, ChildParent } from "../types/child-parent";

/**
 * Centralized Tauri bridge for child-parent relationships. UI components
 * must never call `invoke()` directly — same rule as `parents-api.ts`/
 * `parent-documents-api.ts`. Wraps the full `child_parent_commands.rs`
 * surface (Step 9.5.3), even though only `addParentToChild`/
 * `getChildParents` are consumed as of Step 9.7.1 — same convention
 * `parent-documents-api.ts` already follows.
 */
export function addParentToChild(input: AddParentToChildInput): Promise<ChildParent> {
  return invoke<ChildParent>("add_parent_to_child_command", { input });
}

/** Every parent/guardian relationship linked to one child. */
export function getChildParents(childId: number): Promise<ChildParent[]> {
  return invoke<ChildParent[]>("get_child_parents_command", { childId });
}

/** Every child relationship linked to one parent. */
export function getParentChildren(parentId: number): Promise<ChildParent[]> {
  return invoke<ChildParent[]>("get_parent_children_command", { parentId });
}

export function removeParentFromChild(childParentId: number): Promise<void> {
  return invoke<void>("remove_parent_from_child_command", { childParentId });
}
