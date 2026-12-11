import { useState } from "react";

import { markAllNotificationsRead } from "../api/notification-api";
import { notifyNotificationsChanged } from "../lib/notification-events";

/** Mark-all-read mutation — returns how many were affected, signals `notification-events.ts` on success. */
export function useMarkAllNotificationsRead() {
  const [loading, setLoading] = useState(false);

  async function markAllRead(): Promise<number> {
    setLoading(true);
    try {
      const result = await markAllNotificationsRead();
      notifyNotificationsChanged();
      return result;
    } finally {
      setLoading(false);
    }
  }

  return { markAllRead, loading };
}
