import { useCallback, useEffect, useRef, useState } from "react";

import { listNotifications } from "../api/notification-api";
import { toNotificationErrorMessage } from "../lib/notification-format";
import type { ListNotificationsInput, Notification, PagedResult } from "../types/notification";

interface UseNotificationsResult {
  data: PagedResult<Notification> | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

/** Fetches one page of notifications for `params` — backs the Notifications page's own list. Race-safe, same pattern every other list hook in this project uses. */
export function useNotifications(params: ListNotificationsInput): UseNotificationsResult {
  const [data, setData] = useState<PagedResult<Notification> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listNotifications(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[notifications] list_notifications_command failed:", err);
        setError(toNotificationErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, loading, error, reload };
}
