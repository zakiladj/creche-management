import { useState } from "react";

import { markNotificationRead } from "../api/notification-api";
import { notifyNotificationsChanged } from "../lib/notification-events";
import type { Notification } from "../types/notification";

/** Mark-one-read mutation — signals `notification-events.ts` on success so the header badge updates immediately. */
export function useMarkNotificationRead() {
  const [loading, setLoading] = useState(false);

  async function markRead(id: number): Promise<Notification> {
    setLoading(true);
    try {
      const result = await markNotificationRead(id);
      notifyNotificationsChanged();
      return result;
    } finally {
      setLoading(false);
    }
  }

  return { markRead, loading };
}
