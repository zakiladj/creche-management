import { useState } from "react";

import { dismissNotification } from "../api/notification-api";
import { notifyNotificationsChanged } from "../lib/notification-events";
import type { Notification } from "../types/notification";

/** Dismiss mutation — separate from read state (never deletes history). Signals `notification-events.ts` on success. */
export function useDismissNotification() {
  const [loading, setLoading] = useState(false);

  async function dismiss(id: number): Promise<Notification> {
    setLoading(true);
    try {
      const result = await dismissNotification(id);
      notifyNotificationsChanged();
      return result;
    } finally {
      setLoading(false);
    }
  }

  return { dismiss, loading };
}
