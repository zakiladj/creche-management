//! The customizable ASSISTANT access matrix (Phase 16.1) — mirrors the
//! `user_permissions` table (migration 0016) 1:1. `Module` deliberately
//! excludes `USERS`: user management is ADMIN-only and is never a
//! customizable permission row (`CLAUDE.md`'s own rule on this).

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};

/// A closed, 11-value set — every module an ASSISTANT's access can be
/// customized for. Adding a 12th module later is a new migration (the
/// `CHECK` constraint on `user_permissions.module` is just as closed),
/// never a free-text column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum Module {
    Children,
    Parents,
    Employees,
    Classes,
    Subscriptions,
    Attendance,
    Finance,
    Reports,
    Planning,
    Notifications,
    Settings,
}

impl Module {
    pub(crate) const ALL: [Module; 11] = [
        Module::Children,
        Module::Parents,
        Module::Employees,
        Module::Classes,
        Module::Subscriptions,
        Module::Attendance,
        Module::Finance,
        Module::Reports,
        Module::Planning,
        Module::Notifications,
        Module::Settings,
    ];

    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            Module::Children => "CHILDREN",
            Module::Parents => "PARENTS",
            Module::Employees => "EMPLOYEES",
            Module::Classes => "CLASSES",
            Module::Subscriptions => "SUBSCRIPTIONS",
            Module::Attendance => "ATTENDANCE",
            Module::Finance => "FINANCE",
            Module::Reports => "REPORTS",
            Module::Planning => "PLANNING",
            Module::Notifications => "NOTIFICATIONS",
            Module::Settings => "SETTINGS",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "CHILDREN" => Ok(Module::Children),
            "PARENTS" => Ok(Module::Parents),
            "EMPLOYEES" => Ok(Module::Employees),
            "CLASSES" => Ok(Module::Classes),
            "SUBSCRIPTIONS" => Ok(Module::Subscriptions),
            "ATTENDANCE" => Ok(Module::Attendance),
            "FINANCE" => Ok(Module::Finance),
            "REPORTS" => Ok(Module::Reports),
            "PLANNING" => Ok(Module::Planning),
            "NOTIFICATIONS" => Ok(Module::Notifications),
            "SETTINGS" => Ok(Module::Settings),
            other => Err(format!("invalid module '{other}'")),
        }
    }
}

impl ToSql for Module {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for Module {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        Module::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// One module's effective access for one user — `can_manage: true`
/// always implies `can_view: true`; this invariant is enforced in
/// `user_service.rs` on every write (`CLAUDE.md` rule on MANAGE/VIEW),
/// never trusted as already-true on a value arriving from the
/// frontend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ModulePermission {
    pub module: Module,
    pub can_view: bool,
    pub can_manage: bool,
}

/// The ONE canonical source for an Assistant's starting permission
/// profile (`CLAUDE.md`'s own "single default permissions source"
/// rule) — read by `user_service::create_user` to seed a brand-new
/// Assistant's `user_permissions` rows, and by the `get_default_assistant_permissions_command`
/// the Create User UI calls to render its initial matrix. Never
/// duplicated as a second hardcoded list in the frontend or in tests —
/// every test that needs "the defaults" calls this same function.
/// Fills in every one of the 11 modules missing from `existing` with
/// `can_view: false, can_manage: false` — so a user-management UI can
/// always render a fixed, complete-every-time matrix (no module ever
/// silently absent from a checkbox row) regardless of how sparse the
/// underlying `user_permissions` rows are. Purely a display-shaping
/// helper; never itself persisted — `user_service.rs` still only ever
/// writes the rows an Admin actually set to something other than
/// VIEW=false/MANAGE=false (an omitted module keeps having no row at
/// all in the database, exactly as before).
pub(crate) fn with_every_module(existing: Vec<ModulePermission>) -> Vec<ModulePermission> {
    Module::ALL
        .iter()
        .map(|module| existing.iter().find(|permission| permission.module == *module).copied().unwrap_or(ModulePermission { module: *module, can_view: false, can_manage: false }))
        .collect()
}

pub(crate) fn default_assistant_permissions() -> Vec<ModulePermission> {
    vec![
        ModulePermission { module: Module::Children, can_view: true, can_manage: true },
        ModulePermission { module: Module::Parents, can_view: true, can_manage: true },
        ModulePermission { module: Module::Attendance, can_view: true, can_manage: true },
        ModulePermission { module: Module::Subscriptions, can_view: true, can_manage: false },
        ModulePermission { module: Module::Finance, can_view: false, can_manage: false },
        ModulePermission { module: Module::Employees, can_view: false, can_manage: false },
        ModulePermission { module: Module::Reports, can_view: true, can_manage: false },
        ModulePermission { module: Module::Classes, can_view: true, can_manage: false },
        ModulePermission { module: Module::Planning, can_view: true, can_manage: false },
        ModulePermission { module: Module::Notifications, can_view: true, can_manage: true },
        ModulePermission { module: Module::Settings, can_view: false, can_manage: false },
    ]
}
