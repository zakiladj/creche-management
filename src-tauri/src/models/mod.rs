pub(crate) mod cash;
pub(crate) mod expense;
pub(crate) mod attendance;
pub(crate) mod attendance_report;
pub(crate) mod audit;
pub(crate) mod backup;
pub(crate) mod child;
pub(crate) mod child_parent;
pub(crate) mod child_subscription;
pub(crate) mod class;
pub(crate) mod creche_settings;
pub(crate) mod dashboard;
pub(crate) mod dashboard_overview;
pub(crate) mod employee;
pub(crate) mod financial_category;
pub(crate) mod financial_transaction;
pub(crate) mod parent;
pub(crate) mod parent_document;
pub(crate) mod financial_report;
pub(crate) mod notification;
pub(crate) mod permission;
pub(crate) mod schedule_entry;
pub(crate) mod subscription_payment_report;
pub(crate) mod subscription_plan;
pub(crate) mod user;

use serde::Serialize;

/// Generic paginated result returned by list-style commands. Pagination
/// always happens in SQLite (`LIMIT`/`OFFSET`) — the frontend never
/// receives the full row set.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct PagedResult<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub page_size: u32,
    pub total_items: i64,
    pub total_pages: u32,
}

impl<T> PagedResult<T> {
    pub(crate) fn new(items: Vec<T>, page: u32, page_size: u32, total_items: i64) -> Self {
        let total_pages = if total_items == 0 {
            0
        } else {
            ((total_items as u64).div_ceil(page_size as u64)) as u32
        };

        Self {
            items,
            page,
            page_size,
            total_items,
            total_pages,
        }
    }
}
