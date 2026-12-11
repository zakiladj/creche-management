import { invoke } from "@tauri-apps/api/core";

import type {
  ClassesListParams,
  ClassWithStats,
  CreateClassInput,
  PagedResult,
  UpdateClassInput,
} from "../types/class";

/**
 * Centralized Tauri bridge for the Classes feature. UI components must
 * never call `invoke()` directly — they go through functions here
 * instead, so the IPC contract (command name, argument shape) lives in
 * one place. Mirrors `employees-api.ts`/`parents-api.ts` exactly.
 */
export function listClasses(params: ClassesListParams): Promise<PagedResult<ClassWithStats>> {
  return invoke<PagedResult<ClassWithStats>>("list_classes_command", { input: params });
}

export function createClass(input: CreateClassInput): Promise<ClassWithStats> {
  return invoke<ClassWithStats>("create_class_command", { input });
}

/** Fetches a single class by id. Rejects with `{ kind: "NotFound", ... }` if it does not exist. */
export function getClassById(id: number): Promise<ClassWithStats> {
  return invoke<ClassWithStats>("get_class_by_id_command", { classId: id });
}

export function updateClass(id: number, input: UpdateClassInput): Promise<ClassWithStats> {
  return invoke<ClassWithStats>("update_class_command", { id, input });
}

export function deleteClass(id: number): Promise<void> {
  return invoke<void>("delete_class_command", { id });
}
