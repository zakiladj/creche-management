import { useState } from "react";

import { createScheduleEntry } from "../api/schedule-api";
import type { CreateScheduleEntryInput, ScheduleEntry } from "../types/schedule";

/** Create mutation for a schedule entry — mirrors `useCreateAttendance`'s shape: owns its own `loading` flag, re-throws on failure so the caller's dialog decides how to display the error (rule 53's own "guard the submit handler" pattern). */
export function useCreateScheduleEntry() {
  const [loading, setLoading] = useState(false);

  async function createEntry(input: CreateScheduleEntryInput): Promise<ScheduleEntry> {
    setLoading(true);
    try {
      return await createScheduleEntry(input);
    } finally {
      setLoading(false);
    }
  }

  return { createEntry, loading };
}
