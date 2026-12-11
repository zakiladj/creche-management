import { useEffect, useMemo, useState } from "react";
import { Bell, CheckCheck, Loader2, RotateCw } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { PageHeader } from "@/components/page-header";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";

import { usePermission } from "@/features/auth/hooks/use-permission";

import { NotificationCard } from "../components/notification-card";
import { ALL, NotificationFilters, type ReadFilterValue, type SeverityFilterValue, type TypeFilterValue } from "../components/notification-filters";
import { NotificationsPagination } from "../components/notifications-pagination";
import { useDismissNotification } from "../hooks/use-dismiss-notification";
import { useMarkAllNotificationsRead } from "../hooks/use-mark-all-notifications-read";
import { useMarkNotificationRead } from "../hooks/use-mark-notification-read";
import { useNotifications } from "../hooks/use-notifications";
import { useRefreshNotifications } from "../hooks/use-refresh-notifications";
import { toNotificationErrorMessage } from "../lib/notification-format";
import type { ListNotificationsInput } from "../types/notification";

const DEFAULT_PAGE_SIZE = 25;

/**
 * In-App Notifications Foundation (Phase 14.1) — `/notifications`.
 * Opening this page triggers exactly one `refresh_notifications` call
 * (synchronizing alert instances against current domain conditions)
 * plus whatever the "Actualiser" button later re-triggers — never a
 * polling timer. All filtering/pagination is database-side via
 * `list_notifications_command`.
 */
export function NotificationsPage() {
  const { manage: canManageNotifications } = usePermission("NOTIFICATIONS");
  const [readFilter, setReadFilter] = useState<ReadFilterValue>("ALL");
  const [severity, setSeverity] = useState<SeverityFilterValue>(ALL);
  const [notificationType, setNotificationType] = useState<TypeFilterValue>(ALL);
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);

  const { refresh, loading: refreshing } = useRefreshNotifications();
  const { markRead, loading: markingOneRead } = useMarkNotificationRead();
  const { markAllRead, loading: markingAllRead } = useMarkAllNotificationsRead();
  const { dismiss, loading: dismissing } = useDismissNotification();

  // Opening the page is one of this phase's own explicit "controlled
  // moments" for a refresh — never on a timer, only here and on the
  // manual "Actualiser" button below.
  useEffect(() => {
    refresh().catch((err: unknown) => {
      console.error("[notifications] initial refresh_notifications_command failed:", err);
    });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  function resetPage() {
    setPage(1);
  }

  const params = useMemo<ListNotificationsInput>(
    () => ({
      is_read: readFilter === "ALL" ? undefined : readFilter === "UNREAD" ? false : true,
      severity: severity === ALL ? undefined : severity,
      notification_type: notificationType === ALL ? undefined : notificationType,
      page,
      page_size: pageSize,
    }),
    [readFilter, severity, notificationType, page, pageSize],
  );
  const { data, loading, error, reload } = useNotifications(params);

  async function handleRefresh() {
    try {
      const result = await refresh();
      reload();
      if (result.created > 0 || result.resolved > 0) {
        toast.success(`${result.created} nouvelle(s) notification(s), ${result.resolved} résolue(s).`);
      } else {
        toast.info("Aucune nouvelle notification.");
      }
    } catch (err) {
      console.error("[notifications] refresh_notifications_command failed:", err);
      toast.error(toNotificationErrorMessage(err));
    }
  }

  async function handleMarkAllRead() {
    try {
      await markAllRead();
      reload();
      toast.success("Toutes les notifications ont été marquées comme lues.");
    } catch (err) {
      console.error("[notifications] mark_all_notifications_read_command failed:", err);
      toast.error(toNotificationErrorMessage(err));
    }
  }

  async function handleMarkRead(id: number) {
    try {
      await markRead(id);
      reload();
    } catch (err) {
      console.error("[notifications] mark_notification_read_command failed:", err);
      toast.error(toNotificationErrorMessage(err));
    }
  }

  async function handleDismiss(id: number) {
    try {
      await dismiss(id);
      reload();
    } catch (err) {
      console.error("[notifications] dismiss_notification_command failed:", err);
      toast.error(toNotificationErrorMessage(err));
    }
  }

  const hasResults = (data?.items.length ?? 0) > 0;
  const isInitialLoad = loading && data === null;

  return (
    <div>
      <PageHeader title="Notifications" subtitle="Consultez les alertes administratives importantes." />

      {canManageNotifications && (
        <div className="mb-5 flex flex-wrap items-center gap-2">
          <Button variant="outline" onClick={() => void handleRefresh()} disabled={refreshing}>
            {refreshing ? <Loader2 className="size-3.5 animate-spin" /> : <RotateCw className="size-3.5" />}
            Actualiser
          </Button>
          <Button variant="outline" onClick={() => void handleMarkAllRead()} disabled={markingAllRead}>
            {markingAllRead ? <Loader2 className="size-3.5 animate-spin" /> : <CheckCheck className="size-3.5" />}
            Tout marquer comme lu
          </Button>
        </div>
      )}

      <Card className="mb-5">
        <CardContent>
          <NotificationFilters
            readFilter={readFilter}
            onReadFilterChange={(value) => { setReadFilter(value); resetPage(); }}
            severity={severity}
            onSeverityChange={(value) => { setSeverity(value); resetPage(); }}
            notificationType={notificationType}
            onNotificationTypeChange={(value) => { setNotificationType(value); resetPage(); }}
          />
        </CardContent>
      </Card>

      {error ? (
        <ErrorState title="Impossible de charger les notifications." description={error} onRetry={reload} />
      ) : isInitialLoad ? (
        <div className="flex flex-col gap-2">
          {Array.from({ length: 5 }).map((_, index) => (
            <Skeleton key={index} className="h-20 w-full" />
          ))}
        </div>
      ) : !hasResults ? (
        <EmptyState icon={Bell} title="Aucune notification" description="Aucune notification ne correspond à ces filtres." />
      ) : (
        <div className="flex flex-col gap-4">
          <div className={loading ? "flex flex-col gap-2 opacity-60 transition-opacity" : "flex flex-col gap-2 transition-opacity"}>
            {data!.items.map((notification) => (
              <NotificationCard
                key={notification.id}
                notification={notification}
                onMarkRead={() => void handleMarkRead(notification.id)}
                onDismiss={() => void handleDismiss(notification.id)}
                markingRead={markingOneRead}
                dismissing={dismissing}
              />
            ))}
          </div>
          <NotificationsPagination
            page={data!.page}
            pageSize={data!.page_size}
            totalItems={data!.total_items}
            totalPages={data!.total_pages}
            onPageChange={setPage}
            onPageSizeChange={(nextPageSize) => { setPageSize(nextPageSize); resetPage(); }}
          />
        </div>
      )}
    </div>
  );
}
