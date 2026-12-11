import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

import { NOTIFICATION_SEVERITY_LABELS, NOTIFICATION_TYPE_LABELS } from "../lib/notification-format";
import type { NotificationSeverity, NotificationType } from "../types/notification";

export const ALL = "ALL" as const;
export type ReadFilterValue = "ALL" | "UNREAD" | "READ";
export type SeverityFilterValue = NotificationSeverity | typeof ALL;
export type TypeFilterValue = NotificationType | typeof ALL;

const SEVERITIES: NotificationSeverity[] = ["INFO", "WARNING", "CRITICAL"];
const TYPES: NotificationType[] = ["SUBSCRIPTION", "PAYMENT", "ATTENDANCE", "PLANNING", "SYSTEM"];

interface NotificationFiltersProps {
  readFilter: ReadFilterValue;
  onReadFilterChange: (value: ReadFilterValue) => void;
  severity: SeverityFilterValue;
  onSeverityChange: (value: SeverityFilterValue) => void;
  notificationType: TypeFilterValue;
  onNotificationTypeChange: (value: TypeFilterValue) => void;
}

/** Lightweight filters for the Notifications page — Tous/Non lus/Lus toggle, plus Type/Niveau dropdowns. Database-side: the selected values flow straight into `list_notifications_command`, nothing is filtered in React. */
export function NotificationFilters({ readFilter, onReadFilterChange, severity, onSeverityChange, notificationType, onNotificationTypeChange }: NotificationFiltersProps) {
  return (
    <div className="flex flex-col gap-4 sm:flex-row sm:items-end sm:flex-wrap">
      <div className="flex items-center gap-2">
        <Button variant={readFilter === "ALL" ? "default" : "outline"} size="sm" onClick={() => onReadFilterChange("ALL")}>
          Tous
        </Button>
        <Button variant={readFilter === "UNREAD" ? "default" : "outline"} size="sm" onClick={() => onReadFilterChange("UNREAD")}>
          Non lus
        </Button>
        <Button variant={readFilter === "READ" ? "default" : "outline"} size="sm" onClick={() => onReadFilterChange("READ")}>
          Lus
        </Button>
      </div>

      <div className="flex flex-1 flex-col gap-1.5 sm:max-w-48">
        <Label htmlFor="notification-type-filter">Type</Label>
        <Select value={notificationType} onValueChange={(value) => onNotificationTypeChange(value as TypeFilterValue)}>
          <SelectTrigger id="notification-type-filter" className="w-full">
            <SelectValue placeholder="Tous">{(value: TypeFilterValue) => (value === ALL ? "Tous" : NOTIFICATION_TYPE_LABELS[value])}</SelectValue>
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL}>Tous</SelectItem>
            {TYPES.map((type) => (
              <SelectItem key={type} value={type}>
                {NOTIFICATION_TYPE_LABELS[type]}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>

      <div className="flex flex-1 flex-col gap-1.5 sm:max-w-48">
        <Label htmlFor="notification-severity-filter">Niveau</Label>
        <Select value={severity} onValueChange={(value) => onSeverityChange(value as SeverityFilterValue)}>
          <SelectTrigger id="notification-severity-filter" className="w-full">
            <SelectValue placeholder="Tous">{(value: SeverityFilterValue) => (value === ALL ? "Tous" : NOTIFICATION_SEVERITY_LABELS[value])}</SelectValue>
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL}>Tous</SelectItem>
            {SEVERITIES.map((option) => (
              <SelectItem key={option} value={option}>
                {NOTIFICATION_SEVERITY_LABELS[option]}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
    </div>
  );
}
