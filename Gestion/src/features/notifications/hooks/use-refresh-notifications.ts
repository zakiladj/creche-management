import { useState } from "react";

import { refreshNotifications } from "../api/notification-api";
import { notifyNotificationsChanged } from "../lib/notification-events";
import type { RefreshNotificationsResult } from "../types/notification";

/**
 * Synchronizes notification instances against current domain
 * conditions — called only on an explicit action (page load, manual
 * "Actualiser"), never a timer. Signals `notification-events.ts` on
 * success so the header badge picks up any newly-created alerts.
 */
export function useRefreshNotifications() {
  const [loading, setLoading] = useState(false);

  async function refresh(): Promise<RefreshNotificationsResult> {
    setLoading(true);
    try {
      const result = await refreshNotifications();
      notifyNotificationsChanged();
      return result;
    } finally {
      setLoading(false);
    }
  }

  return { refresh, loading };
}
