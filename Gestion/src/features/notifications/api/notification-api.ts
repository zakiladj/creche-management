import { invoke } from "@tauri-apps/api/core";

import type {
  ListNotificationsInput,
  Notification,
  PagedResult,
  RefreshNotificationsResult,
} from "../types/notification";

/**
 * Centralized Tauri bridge for the In-App Notifications Foundation
 * (Phase 14.1). UI components must never call `invoke()` directly —
 * they go through functions here instead, mirroring every other
 * feature's own `*-api.ts`.
 */
export function listNotifications(input: ListNotificationsInput): Promise<PagedResult<Notification>> {
  return invoke<PagedResult<Notification>>("list_notifications_command", { input });
}

export function getUnreadNotificationCount(): Promise<number> {
  return invoke<number>("get_unread_notification_count_command");
}

export function markNotificationRead(id: number): Promise<Notification> {
  return invoke<Notification>("mark_notification_read_command", { id });
}

export function markAllNotificationsRead(): Promise<number> {
  return invoke<number>("mark_all_notifications_read_command");
}

export function dismissNotification(id: number): Promise<Notification> {
  return invoke<Notification>("dismiss_notification_command", { id });
}

/** Synchronizes notification instances against current domain conditions — never called on a timer, only on an explicit user/session action. */
export function refreshNotifications(): Promise<RefreshNotificationsResult> {
  return invoke<RefreshNotificationsResult>("refresh_notifications_command");
}
