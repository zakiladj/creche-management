import { useState } from "react";

import { updateScheduleEntry } from "../api/schedule-api";
import type { ScheduleEntry, UpdateScheduleEntryInput } from "../types/schedule";

/** Update mutation for a schedule entry — same shape as `useCreateScheduleEntry`. */
export function useUpdateScheduleEntry() {
  const [loading, setLoading] = useState(false);

  async function updateEntry(id: number, input: UpdateScheduleEntryInput): Promise<ScheduleEntry> {
    setLoading(true);
    try {
      return await updateScheduleEntry(id, input);
    } finally {
      setLoading(false);
    }
  }

  return { updateEntry, loading };
}
