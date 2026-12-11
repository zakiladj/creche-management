use serde::{Deserialize, Serialize};

use super::financial_transaction::TransactionType;

/// Domain model mirroring the `financial_categories` table (migration
/// 0011, Phase 10.7) — a small, seeded lookup table
/// (`CHILD_SUBSCRIPTION_CATEGORY_ID` in
/// `financial_transaction_repository.rs` relies on the exact seeded
/// row order) used to classify `financial_transactions.category_id`.
/// Read-only from the frontend this phase — no create/update/delete
/// command exists yet, since nothing in this phase's spec asked for
/// category management UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct FinancialCategory {
    pub id: i64,
    pub name: String,
    /// Rust field named `category_type`, not `type` (`type` is a
    /// reserved keyword) — reuses `TransactionType` rather than a
    /// second, identical REVENUE/EXPENSE enum, since a category's own
    /// side is exactly the same closed set a transaction's is.
    pub category_type: TransactionType,
    pub created_at: String,
    pub updated_at: String,
}
