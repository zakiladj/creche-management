//! Repository layer for the Crèche Settings module (Phase 10.5),
//! mirroring `subscription_plan_repository.rs`'s `SELECT_COLUMNS`/
//! row-mapper shape, adapted for a genuine singleton: there is no
//! `list`/`delete`, and both `create`/`update` always target the same
//! fixed `id`.
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::creche_settings::CrecheSettings;

/// The one and only row this table will ever hold. Every insert this
/// project performs writes this literal id — the `PRIMARY KEY`
/// constraint then makes a second row structurally impossible (see
/// migration 0010's own doc comment).
pub(crate) const SETTINGS_ID: i64 = 1;

const SELECT_COLUMNS: &str = "id, name, logo_path, address, phone, secondary_phone, email, \
     registration_number, director_name, description, created_at, updated_at";

/// Already-validated data ready to be inserted. Built by the service
/// layer, only when no row exists yet. `logo_path` is deliberately
/// absent — see `CrecheSettings`'s own doc comment; set only via
/// `update_logo_path` below, after the file has actually been copied.
pub(crate) struct NewCrecheSettings {
    pub name: String,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub secondary_phone: Option<String>,
    pub email: Option<String>,
    pub registration_number: Option<String>,
    pub director_name: Option<String>,
    pub description: Option<String>,
}

/// Already-validated data ready to overwrite the settings row. Same
/// shape as `NewCrecheSettings`.
pub(crate) struct UpdatedCrecheSettings {
    pub name: String,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub secondary_phone: Option<String>,
    pub email: Option<String>,
    pub registration_number: Option<String>,
    pub director_name: Option<String>,
    pub description: Option<String>,
}

fn map_row_to_creche_settings(row: &Row) -> rusqlite::Result<CrecheSettings> {
    Ok(CrecheSettings {
        id: row.get(0)?,
        name: row.get(1)?,
        logo_path: row.get(2)?,
        address: row.get(3)?,
        phone: row.get(4)?,
        secondary_phone: row.get(5)?,
        email: row.get(6)?,
        registration_number: row.get(7)?,
        director_name: row.get(8)?,
        description: row.get(9)?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}

/// Fetches the singleton settings row, or `Ok(None)` if it has never
/// been saved yet — a normal, expected state ("View current
/// information" before anything has been entered), not an error.
pub(crate) fn get_creche_settings(conn: &Connection) -> rusqlite::Result<Option<CrecheSettings>> {
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM creche_settings WHERE id = ?1"),
        [SETTINGS_ID],
        map_row_to_creche_settings,
    )
    .optional()
}

/// Inserts the singleton settings row at `SETTINGS_ID`. Callers must
/// only ever call this when `get_creche_settings` has already returned
/// `None` — the service layer enforces that check; a second attempt
/// fails at the database level (the `PRIMARY KEY` is already taken).
pub(crate) fn insert_creche_settings(conn: &Connection, data: &NewCrecheSettings) -> rusqlite::Result<CrecheSettings> {
    conn.execute(
        "INSERT INTO creche_settings (
            id, name, address, phone, secondary_phone, email,
            registration_number, director_name, description, created_at, updated_at
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9,
            strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        )",
        (
            SETTINGS_ID,
            &data.name,
            &data.address,
            &data.phone,
            &data.secondary_phone,
            &data.email,
            &data.registration_number,
            &data.director_name,
            &data.description,
        ),
    )?;

    get_creche_settings(conn)?.ok_or(rusqlite::Error::QueryReturnedNoRows)
}

/// Overwrites the singleton settings row's editable fields (everything
/// except `logo_path`) and bumps `updated_at`. Returns `Ok(None)` if no
/// row exists yet — the service layer decides whether to insert or
/// update by checking `get_creche_settings` first.
pub(crate) fn update_creche_settings(
    conn: &Connection,
    data: &UpdatedCrecheSettings,
) -> rusqlite::Result<Option<CrecheSettings>> {
    let affected = conn.execute(
        "UPDATE creche_settings SET
            name = ?1,
            address = ?2,
            phone = ?3,
            secondary_phone = ?4,
            email = ?5,
            registration_number = ?6,
            director_name = ?7,
            description = ?8,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?9",
        (
            &data.name,
            &data.address,
            &data.phone,
            &data.secondary_phone,
            &data.email,
            &data.registration_number,
            &data.director_name,
            &data.description,
            SETTINGS_ID,
        ),
    )?;

    if affected == 0 {
        return Ok(None);
    }

    get_creche_settings(conn)
}

/// Overwrites `logo_path` and bumps `updated_at`. Used only by
/// `creche_settings_service::import_creche_logo`, after the image has
/// been decoded, resized, and saved to disk — mirrors
/// `employee_repository::update_photo_path` exactly. Returns `Ok(None)`
/// if no settings row exists yet (the logo can only be attached to an
/// already-saved settings row, same as an employee's photo requiring
/// an already-created employee).
pub(crate) fn update_logo_path(conn: &Connection, logo_path: &str) -> rusqlite::Result<Option<CrecheSettings>> {
    let affected = conn.execute(
        "UPDATE creche_settings SET logo_path = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?2",
        (logo_path, SETTINGS_ID),
    )?;

    if affected == 0 {
        return Ok(None);
    }

    get_creche_settings(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn sample_new_settings() -> NewCrecheSettings {
        NewCrecheSettings {
            name: "Crèche Ali Wa Meriem".to_string(),
            address: Some("11 Rue Djouhel Boumedien, Sidi Bel Abbes".to_string()),
            phone: Some("0658718913".to_string()),
            secondary_phone: None,
            email: Some("aliwameriem@gmail.com".to_string()),
            registration_number: None,
            director_name: None,
            description: None,
        }
    }

    #[test]
    fn get_creche_settings_returns_none_before_anything_is_saved() {
        let conn = setup_db();
        assert!(get_creche_settings(&conn).unwrap().is_none());
    }

    #[test]
    fn insert_creche_settings_inserts_and_returns_the_row() {
        let conn = setup_db();

        let settings = insert_creche_settings(&conn, &sample_new_settings()).unwrap();

        assert_eq!(settings.id, SETTINGS_ID);
        assert_eq!(settings.name, "Crèche Ali Wa Meriem");
        assert_eq!(settings.address.as_deref(), Some("11 Rue Djouhel Boumedien, Sidi Bel Abbes"));
        assert_eq!(settings.logo_path, None);
        assert!(!settings.created_at.is_empty());
        assert_eq!(settings.created_at, settings.updated_at);
    }

    #[test]
    fn get_creche_settings_returns_the_inserted_row() {
        let conn = setup_db();
        insert_creche_settings(&conn, &sample_new_settings()).unwrap();

        let fetched = get_creche_settings(&conn).unwrap().expect("settings exist");

        assert_eq!(fetched.name, "Crèche Ali Wa Meriem");
    }

    #[test]
    fn update_creche_settings_overwrites_fields_and_preserves_created_at() {
        let conn = setup_db();
        let created = insert_creche_settings(&conn, &sample_new_settings()).unwrap();

        let update = UpdatedCrecheSettings {
            name: "Crèche Les Petits Anges".to_string(),
            address: Some("Nouvelle adresse".to_string()),
            phone: Some("0550000000".to_string()),
            secondary_phone: Some("0660000000".to_string()),
            email: Some("contact@example.com".to_string()),
            registration_number: Some("REG-2026-001".to_string()),
            director_name: Some("Amina Kadi".to_string()),
            description: Some("Une crèche pour tous.".to_string()),
        };

        let updated = update_creche_settings(&conn, &update).unwrap().expect("settings exist");

        assert_eq!(updated.name, "Crèche Les Petits Anges");
        assert_eq!(updated.director_name.as_deref(), Some("Amina Kadi"));
        assert_eq!(updated.created_at, created.created_at);
    }

    #[test]
    fn update_creche_settings_returns_none_when_no_row_exists_yet() {
        let conn = setup_db();
        let update = UpdatedCrecheSettings {
            name: "Crèche Ali Wa Meriem".to_string(),
            address: None,
            phone: None,
            secondary_phone: None,
            email: None,
            registration_number: None,
            director_name: None,
            description: None,
        };

        assert!(update_creche_settings(&conn, &update).unwrap().is_none());
    }

    #[test]
    fn update_logo_path_sets_the_path_and_bumps_updated_at() {
        let conn = setup_db();
        insert_creche_settings(&conn, &sample_new_settings()).unwrap();

        let updated = update_logo_path(&conn, "/media/creche/logo.jpg").unwrap().expect("settings exist");

        assert_eq!(updated.logo_path.as_deref(), Some("/media/creche/logo.jpg"));
    }

    #[test]
    fn update_logo_path_returns_none_when_no_settings_row_exists_yet() {
        let conn = setup_db();
        assert!(update_logo_path(&conn, "/media/creche/logo.jpg").unwrap().is_none());
    }
}
