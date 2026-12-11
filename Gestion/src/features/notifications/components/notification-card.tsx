import { CalendarCheck, CalendarRange, CreditCard, Info, Repeat, Check, X } from "lucide-react";
import { useNavigate } from "react-router";
import type { LucideIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { usePermission } from "@/features/auth/hooks/use-permission";

import { SeverityBadge } from "./severity-badge";
import { formatRelativeTimeFr } from "../lib/notification-format";
import type { Notification } from "../types/notification";

const TYPE_ICONS: Record<Notification["notification_type"], LucideIcon> = {
  SUBSCRIPTION: Repeat,
  PAYMENT: CreditCard,
  ATTENDANCE: CalendarCheck,
  PLANNING: CalendarRange,
  SYSTEM: Info,
};

interface NotificationCardProps {
  notification: Notification;
  onMarkRead: () => void;
  onDismiss: () => void;
  markingRead: boolean;
  dismissing: boolean;
}

/**
 * Resolves the safe click-through target for `notification`, or
 * `null` when none exists (rule: "do not invent broken routes" — the
 * content area then shows information only). `SUBSCRIPTION`/`PAYMENT`
 * notifications carry `entity_type`/`entity_id` (always `CHILD`/
 * `children.id` this phase). `PLANNING` reminders carry neither —
 * `schedule_entries` has no dedicated detail route to link a specific
 * row to, and `entity_type` is a closed, database-`CHECK`-constrained
 * set that does not include a `SCHEDULE_ENTRY` value (extending it
 * would need a new migration, not justified for a plain "view the
 * week" link) — so they navigate to the Planning page itself by
 * `notification_type` instead of by entity.
 */
function resolveNavigationTarget(notification: Notification): string | null {
  if (notification.entity_type === "CHILD" && notification.entity_id !== null) {
    return `/children/${notification.entity_id}`;
  }
  if (notification.notification_type === "PLANNING") {
    return "/planning";
  }
  return null;
}

/**
 * One compact notification row — icon (by type), title, short
 * message, severity badge, relative time, and a read/unread visual
 * marker (a small primary-colored dot — never a heavy highlight).
 * Clicking the main content area navigates to the related entity or
 * page when safely available (`resolveNavigationTarget`) and marks
 * the notification read in the same action — the same "click =
 * acknowledge + go there" behavior a notification center is expected
 * to have. When no safe navigation target exists, the content area
 * shows information only.
 */
export function NotificationCard({ notification, onMarkRead, onDismiss, markingRead, dismissing }: NotificationCardProps) {
  const navigate = useNavigate();
  const { manage: canManageNotifications } = usePermission("NOTIFICATIONS");
  const Icon = TYPE_ICONS[notification.notification_type];
  const navigationTarget = resolveNavigationTarget(notification);
  const canNavigate = navigationTarget !== null;

  /** `mark_notification_read_command`/`dismiss_notification_command` both require `NOTIFICATIONS` `can_manage` (Phase 16.1) — only mark-as-read on click-through when that's actually allowed, so a view-only Assistant can still navigate without a failed background mutation. */
  function handleContentClick() {
    if (!notification.is_read && canManageNotifications) onMarkRead();
    if (navigationTarget) navigate(navigationTarget);
  }

  return (
    <Card size="sm">
      <CardContent className="flex items-start gap-3">
        <div className="flex size-8 shrink-0 items-center justify-center rounded-md bg-primary/10 text-primary">
          <Icon className="size-4" />
        </div>

        <button
          type="button"
          onClick={handleContentClick}
          className={`flex flex-1 flex-col gap-1 text-left ${canNavigate ? "cursor-pointer" : "cursor-default"}`}
        >
          <div className="flex flex-wrap items-center gap-2">
            {!notification.is_read ? <span className="size-2 shrink-0 rounded-full bg-primary" aria-label="Non lu" /> : null}
            <span className="text-sm font-medium text-foreground">{notification.title}</span>
            <SeverityBadge severity={notification.severity} />
          </div>
          <p className="text-sm text-muted-foreground">{notification.message}</p>
          <span className="text-xs text-muted-foreground">{formatRelativeTimeFr(notification.created_at)}</span>
        </button>

        {canManageNotifications && (
          <div className="flex shrink-0 gap-1">
            {!notification.is_read ? (
              <Button variant="outline" size="icon-sm" aria-label="Marquer comme lu" disabled={markingRead} onClick={onMarkRead}>
                <Check className="size-3.5" />
              </Button>
            ) : null}
            <Button variant="ghost" size="icon-sm" aria-label="Archiver" disabled={dismissing} onClick={onDismiss}>
              <X className="size-3.5" />
            </Button>
          </div>
        )}
      </CardContent>
    </Card>
  );
}
