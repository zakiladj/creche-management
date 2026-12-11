import { useCallback, useEffect, useRef, useState } from "react";

import { getUnreadNotificationCount } from "../api/notification-api";
import { onNotificationsChanged } from "../lib/notification-events";
import { toNotificationErrorMessage } from "../lib/notification-format";

interface UseUnreadNotificationCountResult {
  count: number;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

/**
 * Fetches the unread count once on mount, and again whenever any
 * notification mutation elsewhere signals a change
 * (`notification-events.ts`) — never a polling timer. Backs the
 * header/sidebar bell badge.
 */
export function useUnreadNotificationCount(): UseUnreadNotificationCountResult {
  const [count, setCount] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);

  const fetchCount = useCallback(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getUnreadNotificationCount()
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setCount(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[notifications] get_unread_notification_count_command failed:", err);
        setError(toNotificationErrorMessage(err));
        setLoading(false);
      });
  }, []);

  useEffect(() => {
    fetchCount();
    return onNotificationsChanged(fetchCount);
  }, [fetchCount]);

  return { count, loading, error, reload: fetchCount };
}
