import { invoke } from "@tauri-apps/api/core";

import type {
  CreateScheduleEntryInput,
  ListScheduleEntriesInput,
  ScheduleEntry,
  ScheduleEntryRow,
  UpdateScheduleEntryInput,
} from "../types/schedule";

/**
 * Centralized Tauri bridge for the Weekly Class Scheduling Foundation
 * (Phase 13.1). UI components must never call `invoke()` directly —
 * they go through functions here instead, mirroring every other
 * feature's own `*-api.ts`. A dedicated "get one entry" function was
 * deliberately not added: the Edit dialog reuses the row already
 * loaded by `listScheduleEntries` for the selected week (see
 * `schedule_entry_commands.rs`'s own doc comment on why the backend
 * never exposed one either).
 */
export function createScheduleEntry(input: CreateScheduleEntryInput): Promise<ScheduleEntry> {
  return invoke<ScheduleEntry>("create_schedule_entry_command", { input });
}

export function updateScheduleEntry(id: number, input: UpdateScheduleEntryInput): Promise<ScheduleEntry> {
  return invoke<ScheduleEntry>("update_schedule_entry_command", { id, input });
}

export function deleteScheduleEntry(id: number): Promise<void> {
  return invoke<void>("delete_schedule_entry_command", { id });
}

export function listScheduleEntries(input: ListScheduleEntriesInput): Promise<ScheduleEntryRow[]> {
  return invoke<ScheduleEntryRow[]>("list_schedule_entries_command", { input });
}
