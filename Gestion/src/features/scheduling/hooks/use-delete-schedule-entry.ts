import { useState } from "react";

import { deleteScheduleEntry } from "../api/schedule-api";

/** Delete mutation for a schedule entry — mirrors `useDeleteSubscriptionPlan`'s shape. Wired to a real caller in the same change that introduces it (`DeleteScheduleEntryDialog`), per rule 85. */
export function useDeleteScheduleEntry() {
  const [loading, setLoading] = useState(false);

  async function deleteEntry(id: number): Promise<void> {
    setLoading(true);
    try {
      await deleteScheduleEntry(id);
    } finally {
      setLoading(false);
    }
  }

  return { deleteEntry, loading };
}
