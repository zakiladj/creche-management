import { invoke } from "@tauri-apps/api/core";

import type {
  CreateParentInput,
  PagedResult,
  Parent,
  ParentsListParams,
  UpdateParentInput,
} from "../types/parent";

/**
 * Centralized Tauri bridge for the Parents feature. UI components must
 * never call `invoke()` directly — they go through functions here instead,
 * so the IPC contract (command name, argument shape) lives in one place.
 */
export function listParents(params: ParentsListParams): Promise<PagedResult<Parent>> {
  return invoke<PagedResult<Parent>>("list_parents_command", { input: params });
}

/** Calls the existing `create_parent_command` command. */
export function createParent(input: CreateParentInput): Promise<Parent> {
  return invoke<Parent>("create_parent_command", { input });
}

/** Fetches a single parent by id. Rejects with `{ kind: "NotFound", ... }` if it does not exist. */
export function getParentById(id: number): Promise<Parent> {
  return invoke<Parent>("get_parent_by_id_command", { parentId: id });
}

/** Calls the existing `update_parent_command` command. */
export function updateParent(id: number, input: UpdateParentInput): Promise<Parent> {
  return invoke<Parent>("update_parent_command", { id, input });
}

/** Calls the existing `delete_parent_command` command. */
export function deleteParent(id: number): Promise<void> {
  return invoke<void>("delete_parent_command", { id });
}
