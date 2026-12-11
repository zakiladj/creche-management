import { Bell } from "lucide-react";
import { Link } from "react-router";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { usePermission } from "@/features/auth/hooks/use-permission";

import { useUnreadNotificationCount } from "../hooks/use-unread-notification-count";

/**
 * The header's own unread-count affordance — a plain `Bell` icon
 * button linking to `/notifications`, with a small count `Badge`
 * overlaid when there's at least one unread notification. The count
 * refreshes once on mount and again whenever a notification mutation
 * fires `notification-events.ts` — never a polling timer (this
 * phase's own hard performance requirement).
 */
export function NotificationBell() {
  const { view } = usePermission("NOTIFICATIONS");
  const { count } = useUnreadNotificationCount();

  if (!view) return null;

  return (
    <div className="relative">
      <Button variant="ghost" size="icon" aria-label={count > 0 ? `Notifications (${count} non lues)` : "Notifications"} render={<Link to="/notifications" />}>
        <Bell className="size-4" />
      </Button>
      {count > 0 ? (
        <Badge variant="destructive" className="absolute -top-1 -right-1 h-4 min-w-4 justify-center px-1 text-[0.65rem] leading-none">
          {count > 99 ? "99+" : count}
        </Badge>
      ) : null}
    </div>
  );
}
