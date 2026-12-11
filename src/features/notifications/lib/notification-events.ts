/**
 * A tiny, dependency-free signal so the header/sidebar's unread badge
 * stays in sync with actions taken on the Notifications page (mark
 * one/all read, dismiss, refresh) without polling — this project has
 * no global state library (rule: "No React Query or any
 * data-fetching library"), and the badge lives in the persistent app
 * shell while the actions that change its count happen on a page, two
 * otherwise-unconnected parts of the component tree. A plain
 * `window` `CustomEvent` is the lightest possible mechanism that
 * needs no new dependency: every mutation hook calls
 * `notifyNotificationsChanged()` once it succeeds, and
 * `useUnreadNotificationCount` (and nothing else) listens for it.
 */
const NOTIFICATIONS_CHANGED_EVENT = "creche-manager:notifications-changed";

export function notifyNotificationsChanged(): void {
  window.dispatchEvent(new CustomEvent(NOTIFICATIONS_CHANGED_EVENT));
}

export function onNotificationsChanged(listener: () => void): () => void {
  window.addEventListener(NOTIFICATIONS_CHANGED_EVENT, listener);
  return () => window.removeEventListener(NOTIFICATIONS_CHANGED_EVENT, listener);
}
