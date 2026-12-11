import { invoke } from "@tauri-apps/api/core";

import type {
  CashMovement,
  CashSession,
  CashSessionsListParams,
  ManualCashMovementType,
  UnassignedCashSummary,
} from "../types/cash";
import type { PagedResult } from "../types/finance";

/** Centralized Tauri bridge for the cash register (Phase 19). UI components never call `invoke()` directly. */

export function getCurrentCashSession(): Promise<CashSession | null> {
  return invoke<CashSession | null>("get_current_cash_session_command");
}

export function getCashSession(id: number): Promise<CashSession> {
  return invoke<CashSession>("get_cash_session_command", { id });
}

export function listCashSessions(params: CashSessionsListParams): Promise<PagedResult<CashSession>> {
  return invoke<PagedResult<CashSession>>("list_cash_sessions_command", { input: params });
}

export function listCashMovements(sessionId: number, page: number, pageSize: number): Promise<PagedResult<CashMovement>> {
  return invoke<PagedResult<CashMovement>>("list_cash_movements_command", { input: { session_id: sessionId, page, page_size: pageSize } });
}

export function listUnassignedCashTransactions(): Promise<UnassignedCashSummary> {
  return invoke<UnassignedCashSummary>("list_unassigned_cash_transactions_command");
}

export function openCashSession(openingAmount: number, notes: string | null): Promise<CashSession> {
  return invoke<CashSession>("open_cash_session_command", { input: { opening_amount: openingAmount, notes } });
}

export function closeCashSession(sessionId: number, countedAmount: number, notes: string | null): Promise<CashSession> {
  return invoke<CashSession>("close_cash_session_command", { input: { session_id: sessionId, counted_amount: countedAmount, notes } });
}

export function createManualCashMovement(movementType: ManualCashMovementType, amount: number, reason: string, notes: string | null): Promise<CashMovement> {
  return invoke<CashMovement>("create_manual_cash_movement_command", { input: { movement_type: movementType, amount, reason, notes } });
}

export function cancelCashMovement(movementId: number, reason: string | null): Promise<CashMovement> {
  return invoke<CashMovement>("cancel_cash_movement_command", { movementId, reason });
}
