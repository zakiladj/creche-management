import { invoke } from "@tauri-apps/api/core";

import type { AuditLog, ListAuditLogsInput, PagedResult } from "../types/audit";

/**
 * Centralized Tauri bridge for the Audit Log (Phase 16.2) — Admin
 * -only on the backend (`audit_service::list_audit_logs` calls
 * `auth::require_admin` as its own first step). The only command this
 * feature exposes — deliberately no `get`/`update`/`delete`, matching
 * the append-only, list-only UI need.
 */
export function listAuditLogs(input: ListAuditLogsInput): Promise<PagedResult<AuditLog>> {
  return invoke<PagedResult<AuditLog>>("list_audit_logs_command", { input });
}
