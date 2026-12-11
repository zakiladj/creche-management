//! Service layer for the Subscription Plans module (Phase 10.4),
//! mirroring `class_service.rs`'s exact shape: same
//! validation/error-handling style, same `ListXInput`/paging/sort
//! -whitelist conventions.
#![allow(dead_code)]

use rusqlite::Connection;
use serde::Deserialize;

use crate::error::AppError;
use crate::models::subscription_plan::{DayType, SubscriptionPlan, SubscriptionPlanStatus, SubscriptionType};
use crate::models::PagedResult;
use crate::repositories::child_repository::resolve_sort_direction;
use crate::repositories::subscription_plan_repository::{
    self, NewSubscriptionPlan, SubscriptionPlanListFilter, UpdatedSubscriptionPlan,
};

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const DEFAULT_SORT_COLUMN: &str = "title";
const DEFAULT_SORT_DIRECTION: &str = "ASC";

const MAX_TITLE_LENGTH: usize = 150;
const MAX_DESCRIPTION_LENGTH: usize = 1000;
const MIN_DURATION_DAYS: i64 = 1;
/// Roughly 10 years — generous enough for any realistic plan, but
/// still rejects an obvious data-entry mistake (e.g. an extra digit).
const MAX_DURATION_DAYS: i64 = 3650;

/// Raw input for `create_subscription_plan`. `status` defaults to
/// `ACTIVE` when not supplied — same convention as
/// `CreateEmployeeInput.status`.
#[derive(Debug, Deserialize)]
pub(crate) struct CreateSubscriptionPlanInput {
    pub title: String,
    pub subscription_type: String,
    pub duration_days: i64,
    pub price: f64,
    pub registration_fee: Option<f64>,
    pub books_fee: Option<f64>,
    pub description: Option<String>,
    pub status: Option<String>,
    /// Required (Phase 11.1, "Type de journée *") — unlike `status`,
    /// this has no default: every plan must explicitly state whether
    /// it is a half-day or full-day schedule.
    pub day_type: String,
}

/// Raw input for `update_subscription_plan`. `status` is required here
/// (unlike `CreateSubscriptionPlanInput`) — same asymmetry
/// `UpdateEmployeeInput.status` already has relative to
/// `CreateEmployeeInput.status`.
#[derive(Debug, Deserialize)]
pub(crate) struct UpdateSubscriptionPlanInput {
    pub title: String,
    pub subscription_type: String,
    pub duration_days: i64,
    pub price: f64,
    pub registration_fee: Option<f64>,
    pub books_fee: Option<f64>,
    pub description: Option<String>,
    pub status: String,
    pub day_type: String,
}

/// Raw input for `list_subscription_plans`. Every field is optional;
/// defaults and limits are applied by this service.
#[derive(Debug, Deserialize, Default)]
pub(crate) struct ListSubscriptionPlansInput {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub search: Option<String>,
    pub subscription_type: Option<String>,
    pub status: Option<String>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
}

// --- Validation helpers ---
//
// Deliberate, documented duplicates of the same-named private functions
// in `class_service.rs`/`employee_service.rs` (private there, and both
// files are off-limits to modify this step) — identical logic.

fn require_non_empty(field_name: &str, value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!("{field_name} cannot be empty")));
    }
    Ok(trimmed.to_string())
}

/// Trims a caller-supplied optional string, turning blank input into `None`.
fn normalize_optional(value: &Option<String>) -> Option<String> {
    value.as_ref().and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
}

fn validate_max_length(field_name: &str, value: &str, max_length: usize) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.chars().count() > max_length {
        return Err(AppError::Validation(format!(
            "{field_name} must not exceed {max_length} characters"
        )));
    }
    Ok(trimmed.to_string())
}

fn validate_duration_days(duration_days: i64) -> Result<i64, AppError> {
    if duration_days < MIN_DURATION_DAYS {
        return Err(AppError::Validation(format!(
            "duration_days must be at least {MIN_DURATION_DAYS}"
        )));
    }
    if duration_days > MAX_DURATION_DAYS {
        return Err(AppError::Validation(format!(
            "duration_days must not exceed {MAX_DURATION_DAYS}"
        )));
    }
    Ok(duration_days)
}

/// A monetary amount, when supplied, must be finite and non-negative —
/// the same "no currency/precision policy invented, just an obvious
/// sanity check" reasoning as `employee_service::validate_salary`.
fn validate_amount(field_name: &str, value: f64) -> Result<f64, AppError> {
    if !value.is_finite() || value < 0.0 {
        return Err(AppError::Validation(format!("{field_name} must be a non-negative number")));
    }
    Ok(value)
}

fn parse_subscription_type(value: &str) -> Result<SubscriptionType, AppError> {
    SubscriptionType::parse(value.trim()).map_err(AppError::Validation)
}

fn parse_subscription_plan_status(value: &str) -> Result<SubscriptionPlanStatus, AppError> {
    SubscriptionPlanStatus::parse(value.trim()).map_err(AppError::Validation)
}

fn parse_day_type(value: &str) -> Result<DayType, AppError> {
    DayType::parse(value.trim()).map_err(AppError::Validation)
}

struct ValidatedSubscriptionPlanFields {
    title: String,
    subscription_type: SubscriptionType,
    duration_days: i64,
    price: f64,
    registration_fee: Option<f64>,
    books_fee: Option<f64>,
    description: Option<String>,
    day_type: DayType,
}

/// Runs the domain validation shared by create and update: required
/// fields (`title`, `subscription_type`, `duration_days`, `price` — the
/// four this phase's own spec explicitly names as required), a
/// `duration_days` within `[MIN_DURATION_DAYS, MAX_DURATION_DAYS]`, a
/// non-negative `price`/`registration_fee`/`books_fee`, and a length
/// cap on `title`/`description`. `status` is validated separately (see
/// `CreateSubscriptionPlanInput`/`UpdateSubscriptionPlanInput`'s own
/// note on why its handling differs between create and update).
#[allow(clippy::too_many_arguments)]
fn validate_subscription_plan_fields(
    title: &str,
    subscription_type: &str,
    duration_days: i64,
    price: f64,
    registration_fee: Option<f64>,
    books_fee: Option<f64>,
    description: &Option<String>,
    day_type: &str,
) -> Result<ValidatedSubscriptionPlanFields, AppError> {
    let title = validate_max_length("title", &require_non_empty("title", title)?, MAX_TITLE_LENGTH)?;
    let subscription_type = parse_subscription_type(&require_non_empty("subscription_type", subscription_type)?)?;
    let duration_days = validate_duration_days(duration_days)?;
    let price = validate_amount("price", price)?;
    let registration_fee = match registration_fee {
        Some(raw) => Some(validate_amount("registration_fee", raw)?),
        None => None,
    };
    let books_fee = match books_fee {
        Some(raw) => Some(validate_amount("books_fee", raw)?),
        None => None,
    };
    let description = match normalize_optional(description) {
        Some(raw) => Some(validate_max_length("description", &raw, MAX_DESCRIPTION_LENGTH)?),
        None => None,
    };
    let day_type = parse_day_type(&require_non_empty("day_type", day_type)?)?;

    Ok(ValidatedSubscriptionPlanFields {
        title,
        subscription_type,
        duration_days,
        price,
        registration_fee,
        books_fee,
        description,
        day_type,
    })
}

/// Validates `input` and inserts the new subscription plan. `status`
/// defaults to `ACTIVE` when not supplied — mirrors
/// `employee_service::create_employee`.
pub(crate) fn create_subscription_plan(
    conn: &Connection,
    input: CreateSubscriptionPlanInput,
) -> Result<SubscriptionPlan, AppError> {
    let status = match &input.status {
        Some(raw) => parse_subscription_plan_status(raw)?,
        None => SubscriptionPlanStatus::Active,
    };

    let fields = validate_subscription_plan_fields(
        &input.title,
        &input.subscription_type,
        input.duration_days,
        input.price,
        input.registration_fee,
        input.books_fee,
        &input.description,
        &input.day_type,
    )?;

    let new_plan = NewSubscriptionPlan {
        title: fields.title,
        subscription_type: fields.subscription_type,
        duration_days: fields.duration_days,
        price: fields.price,
        registration_fee: fields.registration_fee,
        books_fee: fields.books_fee,
        description: fields.description,
        status,
        day_type: fields.day_type,
    };

    Ok(subscription_plan_repository::create_subscription_plan(conn, &new_plan)?)
}

/// Fetches a subscription plan by id, returning `AppError::NotFound` if
/// it does not exist.
pub(crate) fn get_subscription_plan_by_id(conn: &Connection, id: i64) -> Result<SubscriptionPlan, AppError> {
    subscription_plan_repository::get_subscription_plan_by_id(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("subscription plan {id} not found")))
}

/// Validates `input` with the same rules as creation and overwrites the
/// plan's editable fields. Never creates a new row: an unknown `id`
/// yields `AppError::NotFound`.
pub(crate) fn update_subscription_plan(
    conn: &Connection,
    id: i64,
    input: UpdateSubscriptionPlanInput,
) -> Result<SubscriptionPlan, AppError> {
    let status = parse_subscription_plan_status(&input.status)?;

    let fields = validate_subscription_plan_fields(
        &input.title,
        &input.subscription_type,
        input.duration_days,
        input.price,
        input.registration_fee,
        input.books_fee,
        &input.description,
        &input.day_type,
    )?;

    let updated = UpdatedSubscriptionPlan {
        title: fields.title,
        subscription_type: fields.subscription_type,
        duration_days: fields.duration_days,
        price: fields.price,
        registration_fee: fields.registration_fee,
        books_fee: fields.books_fee,
        description: fields.description,
        status,
        day_type: fields.day_type,
    };

    subscription_plan_repository::update_subscription_plan(conn, id, &updated)?
        .ok_or_else(|| AppError::NotFound(format!("subscription plan {id} not found")))
}

/// Deletes a subscription plan — a genuine hard delete, the
/// "Supprimer" action this phase's own UI spec asks for. Blocked by
/// the database (surfaces as `AppError::Database`, translated by the
/// existing `From<rusqlite::Error>` impl) whenever any child has ever
/// subscribed to this plan — see migration 0009's own note on that
/// foreign key; no special friendly-message translation is added here,
/// matching `delete_class`'s own precedent for its teacher-in-use case.
pub(crate) fn delete_subscription_plan(conn: &Connection, id: i64) -> Result<(), AppError> {
    let deleted = subscription_plan_repository::delete_subscription_plan(conn, id)?;
    if !deleted {
        return Err(AppError::NotFound(format!("subscription plan {id} not found")));
    }
    Ok(())
}

/// Normalizes `input` (defaults, limits, whitelist checks) and returns
/// one page of subscription plans.
pub(crate) fn list_subscription_plans(
    conn: &Connection,
    input: ListSubscriptionPlansInput,
) -> Result<PagedResult<SubscriptionPlan>, AppError> {
    let page = input.page.unwrap_or(DEFAULT_PAGE);
    if page < 1 {
        return Err(AppError::Validation("page must be at least 1".to_string()));
    }

    let page_size = input.page_size.unwrap_or(DEFAULT_PAGE_SIZE);
    if page_size < 1 {
        return Err(AppError::Validation(
            "page_size must be at least 1".to_string(),
        ));
    }
    if page_size > MAX_PAGE_SIZE {
        return Err(AppError::Validation(format!(
            "page_size must not exceed {MAX_PAGE_SIZE}"
        )));
    }

    let sort_column = match &input.sort_by {
        Some(raw) => subscription_plan_repository::resolve_sort_column(raw)
            .ok_or_else(|| AppError::Validation(format!("invalid sort field: {raw}")))?,
        None => DEFAULT_SORT_COLUMN,
    };

    let sort_direction = match &input.sort_direction {
        // Reuses `child_repository::resolve_sort_direction` rather than
        // duplicating it — same reasoning `class_service.rs`/
        // `employee_service.rs` already documented for doing this.
        Some(raw) => resolve_sort_direction(raw)
            .ok_or_else(|| AppError::Validation(format!("invalid sort direction: {raw}")))?,
        None => DEFAULT_SORT_DIRECTION,
    };

    let subscription_type = match &input.subscription_type {
        Some(raw) => Some(parse_subscription_type(raw)?),
        None => None,
    };

    let status = match &input.status {
        Some(raw) => Some(parse_subscription_plan_status(raw)?),
        None => None,
    };

    let filter = SubscriptionPlanListFilter {
        search: normalize_optional(&input.search),
        subscription_type,
        status,
        sort_column,
        sort_direction,
        page,
        page_size,
    };

    let (items, total_items) = subscription_plan_repository::list_subscription_plans(conn, &filter)?;
    Ok(PagedResult::new(items, page, page_size, total_items))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn valid_input() -> CreateSubscriptionPlanInput {
        CreateSubscriptionPlanInput {
            title: "Abonnement Mensuel Standard".to_string(),
            subscription_type: "MONTHLY".to_string(),
            duration_days: 30,
            price: 8000.0,
            registration_fee: None,
            books_fee: None,
            description: None,
            status: None,
            day_type: "FULL_DAY".to_string(),
        }
    }

    fn valid_update_input() -> UpdateSubscriptionPlanInput {
        UpdateSubscriptionPlanInput {
            title: "Abonnement Mensuel Standard".to_string(),
            subscription_type: "MONTHLY".to_string(),
            duration_days: 30,
            price: 8000.0,
            registration_fee: None,
            books_fee: None,
            description: None,
            status: "ACTIVE".to_string(),
            day_type: "FULL_DAY".to_string(),
        }
    }

    #[test]
    fn creates_a_valid_subscription_plan() {
        let conn = setup_db();

        let plan = create_subscription_plan(&conn, valid_input()).expect("should create plan");

        assert_eq!(plan.title, "Abonnement Mensuel Standard");
        assert_eq!(plan.subscription_type, SubscriptionType::Monthly);
        assert_eq!(plan.duration_days, 30);
        assert_eq!(plan.price, 8000.0);
    }

    #[test]
    fn defaults_status_to_active_when_not_supplied() {
        let conn = setup_db();

        let plan = create_subscription_plan(&conn, valid_input()).unwrap();

        assert_eq!(plan.status, SubscriptionPlanStatus::Active);
    }

    #[test]
    fn create_accepts_an_explicit_inactive_status() {
        let conn = setup_db();
        let mut input = valid_input();
        input.status = Some("INACTIVE".to_string());

        let plan = create_subscription_plan(&conn, input).unwrap();

        assert_eq!(plan.status, SubscriptionPlanStatus::Inactive);
    }

    #[test]
    fn creates_a_half_day_plan() {
        let conn = setup_db();
        let mut input = valid_input();
        input.day_type = "HALF_DAY".to_string();

        let plan = create_subscription_plan(&conn, input).unwrap();

        assert_eq!(plan.day_type, DayType::HalfDay);
    }

    #[test]
    fn creates_a_full_day_plan() {
        let conn = setup_db();
        let mut input = valid_input();
        input.day_type = "FULL_DAY".to_string();

        let plan = create_subscription_plan(&conn, input).unwrap();

        assert_eq!(plan.day_type, DayType::FullDay);
    }

    #[test]
    fn rejects_an_empty_day_type() {
        let conn = setup_db();
        let mut input = valid_input();
        input.day_type = "   ".to_string();

        let result = create_subscription_plan(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_an_unknown_day_type() {
        let conn = setup_db();
        let mut input = valid_input();
        input.day_type = "ALL_DAY".to_string();

        let result = create_subscription_plan(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn update_can_change_day_type_from_full_day_to_half_day() {
        let conn = setup_db();
        let created = create_subscription_plan(&conn, valid_input()).unwrap();
        assert_eq!(created.day_type, DayType::FullDay);

        let mut update_input = valid_update_input();
        update_input.day_type = "HALF_DAY".to_string();

        let updated = update_subscription_plan(&conn, created.id, update_input).unwrap();

        assert_eq!(updated.day_type, DayType::HalfDay);
    }

    #[test]
    fn rejects_empty_title() {
        let conn = setup_db();
        let mut input = valid_input();
        input.title = "   ".to_string();

        let result = create_subscription_plan(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_an_unknown_subscription_type() {
        let conn = setup_db();
        let mut input = valid_input();
        input.subscription_type = "WEEKLY".to_string();

        let result = create_subscription_plan(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn accepts_every_documented_subscription_type() {
        let conn = setup_db();

        for subscription_type in ["MONTHLY", "QUARTERLY", "BIANNUAL", "ANNUAL", "OTHER"] {
            let mut input = valid_input();
            input.subscription_type = subscription_type.to_string();

            let result = create_subscription_plan(&conn, input);
            assert!(result.is_ok(), "subscription_type '{subscription_type}' should be accepted");
        }
    }

    #[test]
    fn rejects_zero_duration_days() {
        let conn = setup_db();
        let mut input = valid_input();
        input.duration_days = 0;

        let result = create_subscription_plan(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_duration_days_over_max() {
        let conn = setup_db();
        let mut input = valid_input();
        input.duration_days = MAX_DURATION_DAYS + 1;

        let result = create_subscription_plan(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_negative_price() {
        let conn = setup_db();
        let mut input = valid_input();
        input.price = -100.0;

        let result = create_subscription_plan(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn accepts_a_zero_price() {
        let conn = setup_db();
        let mut input = valid_input();
        input.price = 0.0;

        let result = create_subscription_plan(&conn, input);
        assert!(result.is_ok());
    }

    #[test]
    fn rejects_a_negative_registration_fee() {
        let conn = setup_db();
        let mut input = valid_input();
        input.registration_fee = Some(-500.0);

        let result = create_subscription_plan(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_negative_books_fee() {
        let conn = setup_db();
        let mut input = valid_input();
        input.books_fee = Some(-500.0);

        let result = create_subscription_plan(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn creates_a_plan_with_fees_and_description() {
        let conn = setup_db();
        let mut input = valid_input();
        input.registration_fee = Some(2000.0);
        input.books_fee = Some(1500.0);
        input.description = Some("Formule d'entrée pour les tout-petits".to_string());

        let plan = create_subscription_plan(&conn, input).unwrap();

        assert_eq!(plan.registration_fee, Some(2000.0));
        assert_eq!(plan.books_fee, Some(1500.0));
        assert_eq!(plan.description.as_deref(), Some("Formule d'entrée pour les tout-petits"));
    }

    #[test]
    fn get_nonexistent_subscription_plan_fails() {
        let conn = setup_db();
        let result = get_subscription_plan_by_id(&conn, 999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn update_works_and_preserves_created_at() {
        let conn = setup_db();
        let created = create_subscription_plan(&conn, valid_input()).unwrap();

        let mut update_input = valid_update_input();
        update_input.title = "Abonnement Mensuel Premium".to_string();
        update_input.price = 12000.0;

        let updated = update_subscription_plan(&conn, created.id, update_input).unwrap();

        assert_eq!(updated.title, "Abonnement Mensuel Premium");
        assert_eq!(updated.price, 12000.0);
        assert_eq!(updated.created_at, created.created_at);
    }

    #[test]
    fn update_nonexistent_subscription_plan_fails() {
        let conn = setup_db();
        let result = update_subscription_plan(&conn, 999, valid_update_input());
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn update_rejects_an_unknown_subscription_type() {
        let conn = setup_db();
        let created = create_subscription_plan(&conn, valid_input()).unwrap();

        let mut update_input = valid_update_input();
        update_input.subscription_type = "WEEKLY".to_string();

        let result = update_subscription_plan(&conn, created.id, update_input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn delete_removes_the_plan() {
        let conn = setup_db();
        let created = create_subscription_plan(&conn, valid_input()).unwrap();

        delete_subscription_plan(&conn, created.id).unwrap();

        assert!(matches!(get_subscription_plan_by_id(&conn, created.id), Err(AppError::NotFound(_))));
    }

    #[test]
    fn delete_nonexistent_subscription_plan_fails() {
        let conn = setup_db();
        let result = delete_subscription_plan(&conn, 999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn list_subscription_plans_applies_defaults_and_returns_paged_result() {
        let conn = setup_db();
        create_subscription_plan(&conn, valid_input()).unwrap();

        let result = list_subscription_plans(&conn, ListSubscriptionPlansInput::default()).unwrap();

        assert_eq!(result.page, 1);
        assert_eq!(result.page_size, 25);
        assert_eq!(result.total_items, 1);
        assert_eq!(result.items.len(), 1);
    }

    #[test]
    fn list_subscription_plans_rejects_page_size_over_100() {
        let conn = setup_db();
        let input = ListSubscriptionPlansInput {
            page_size: Some(101),
            ..Default::default()
        };

        let result = list_subscription_plans(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_subscription_plans_rejects_unknown_sort_field() {
        let conn = setup_db();
        let input = ListSubscriptionPlansInput {
            sort_by: Some("id; DROP TABLE subscription_plans".to_string()),
            ..Default::default()
        };

        let result = list_subscription_plans(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_subscription_plans_search_matches_title() {
        let conn = setup_db();
        create_subscription_plan(&conn, valid_input()).unwrap();
        let mut other = valid_input();
        other.title = "Abonnement Annuel Premium".to_string();
        create_subscription_plan(&conn, other).unwrap();

        let input = ListSubscriptionPlansInput {
            search: Some("Annuel".to_string()),
            ..Default::default()
        };

        let result = list_subscription_plans(&conn, input).unwrap();

        assert_eq!(result.total_items, 1);
        assert_eq!(result.items[0].title, "Abonnement Annuel Premium");
    }

    #[test]
    fn list_subscription_plans_rejects_an_unknown_subscription_type_filter() {
        let conn = setup_db();
        let input = ListSubscriptionPlansInput {
            subscription_type: Some("WEEKLY".to_string()),
            ..Default::default()
        };

        let result = list_subscription_plans(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_subscription_plans_rejects_an_unknown_status_filter() {
        let conn = setup_db();
        let input = ListSubscriptionPlansInput {
            status: Some("RETIRED".to_string()),
            ..Default::default()
        };

        let result = list_subscription_plans(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }
}
