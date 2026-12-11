use rusqlite::{Connection, Result as SqlResult};

/// A single versioned, one-shot schema change.
struct Migration {
    version: i32,
    name: &'static str,
    sql: &'static str,
}

/// All migrations, in ascending version order. Each one runs exactly once,
/// tracked by the `schema_migrations` table. Never edit a migration that has
/// already shipped — add a new one instead.
const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "create_children_table",
        sql: include_str!("migrations/0001_create_children.sql"),
    },
    Migration {
        version: 2,
        name: "add_child_contact_medical_fields",
        sql: include_str!("migrations/0002_add_child_contact_medical_fields.sql"),
    },
    Migration {
        version: 3,
        name: "add_child_medical_certificate_fields",
        sql: include_str!("migrations/0003_add_child_medical_certificate_fields.sql"),
    },
    Migration {
        version: 4,
        name: "create_parents_tables",
        sql: include_str!("migrations/0004_create_parents_tables.sql"),
    },
    Migration {
        version: 5,
        name: "create_employees_table",
        sql: include_str!("migrations/0005_create_employees.sql"),
    },
    Migration {
        version: 6,
        name: "add_employee_profile_fields",
        sql: include_str!("migrations/0006_add_employee_profile_fields.sql"),
    },
    Migration {
        version: 7,
        name: "create_classes_table",
        sql: include_str!("migrations/0007_create_classes_table.sql"),
    },
    Migration {
        version: 8,
        name: "add_children_class_id",
        sql: include_str!("migrations/0008_add_children_class_id.sql"),
    },
    Migration {
        version: 9,
        name: "create_subscriptions_tables",
        sql: include_str!("migrations/0009_create_subscriptions_tables.sql"),
    },
    Migration {
        version: 10,
        name: "create_creche_settings",
        sql: include_str!("migrations/0010_create_creche_settings.sql"),
    },
    Migration {
        version: 11,
        name: "create_financial_transactions",
        sql: include_str!("migrations/0011_create_financial_transactions.sql"),
    },
    Migration {
        version: 12,
        name: "create_attendance_records",
        sql: include_str!("migrations/0012_create_attendance_records.sql"),
    },
    Migration {
        version: 13,
        name: "add_subscription_day_type_and_attendance_checkout",
        sql: include_str!("migrations/0013_add_subscription_day_type_and_attendance_checkout.sql"),
    },
    Migration {
        version: 14,
        name: "create_schedule_entries",
        sql: include_str!("migrations/0014_create_schedule_entries.sql"),
    },
    Migration {
        version: 15,
        name: "create_notifications",
        sql: include_str!("migrations/0015_create_notifications.sql"),
    },
    Migration {
        version: 16,
        name: "create_users_and_permissions",
        sql: include_str!("migrations/0016_create_users_and_permissions.sql"),
    },
    Migration {
        version: 17,
        name: "create_audit_logs",
        sql: include_str!("migrations/0017_create_audit_logs.sql"),
    },
    Migration {
        version: 18,
        name: "create_backup_tables",
        sql: include_str!("migrations/0018_create_backup_tables.sql"),
    },
    Migration {
        version: 19,
        name: "expense_management",
        sql: include_str!("migrations/0019_expense_management.sql"),
    },
    Migration {
        version: 20,
        name: "cash_register",
        sql: include_str!("migrations/0020_cash_register.sql"),
    },
];

/// How many migrations this build of the application knows about
/// (currently 18) — Phase 17's backup manifest records this at backup
/// time, and restore compares it against *this* value to refuse an
/// archive made by a newer application version than the one currently
/// running (an older build cannot safely bring forward a schema it
/// was never written against). Restoring an *older* archive is always
/// safe: `run_pending_migrations` below brings any older schema
/// forward automatically, the same way it already does for any
/// pre-existing installation's database file.
pub(crate) fn count() -> i64 {
    MIGRATIONS.len() as i64
}

/// Runs every migration that has not been applied to `conn` yet, in order.
/// Safe to call on every application startup: already-applied migrations
/// are skipped, and existing data is never touched.
pub(crate) fn run_pending_migrations(conn: &mut Connection) -> SqlResult<()> {
    ensure_migrations_table(conn)?;

    for migration in MIGRATIONS {
        if is_migration_applied(conn, migration.version)? {
            continue;
        }
        apply_migration(conn, migration)?;
    }

    Ok(())
}

fn ensure_migrations_table(conn: &Connection) -> SqlResult<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )
}

fn is_migration_applied(conn: &Connection, version: i32) -> SqlResult<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = ?1)",
        [version],
        |row| row.get(0),
    )
}

/// Applies one migration's SQL and records it as applied, in a single
/// transaction, so a failure never leaves the schema half-updated.
fn apply_migration(conn: &mut Connection, migration: &Migration) -> SqlResult<()> {
    let tx = conn.transaction()?;

    tx.execute_batch(migration.sql)?;
    tx.execute(
        "INSERT INTO schema_migrations (version, name, applied_at)
         VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
        (migration.version, migration.name),
    )?;

    tx.commit()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal set of NOT NULL columns required to insert a child row in tests.
    const INSERT_CHILD_SQL: &str = "INSERT INTO children (
            registration_number, first_name, last_name, date_of_birth,
            gender, enrollment_date, status, created_at, updated_at
        ) VALUES (?1, ?2, 'Doe', '2020-01-01', ?3, '2024-01-01', ?4, '2024-01-01T00:00:00Z', '2024-01-01T00:00:00Z')";

    fn setup_migrated_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        run_pending_migrations(&mut conn).expect("run migrations");
        conn
    }

    #[test]
    fn fresh_database_initializes_successfully() {
        let conn = Connection::open_in_memory().expect("open in-memory database");
        conn.query_row("SELECT 1", [], |_| Ok(())).expect("basic query works");
    }

    #[test]
    fn migration_1_creates_the_expected_schema() {
        let conn = setup_migrated_db();

        let children_exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'children')",
                [],
                |row| row.get(0),
            )
            .expect("query sqlite_master");
        assert!(children_exists, "children table should exist");

        let applied: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 1)",
                [],
                |row| row.get(0),
            )
            .expect("query schema_migrations");
        assert!(applied, "migration 1 should be recorded as applied");
    }

    #[test]
    fn running_migrations_twice_does_not_reapply_migration_1() {
        let mut conn = setup_migrated_db();

        run_pending_migrations(&mut conn).expect("second migration run should be a no-op");

        let applied_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM schema_migrations WHERE version = 1",
                [],
                |row| row.get(0),
            )
            .expect("count schema_migrations rows");
        assert_eq!(applied_count, 1, "migration 1 must be recorded exactly once");
    }

    #[test]
    fn registration_number_uniqueness_is_enforced() {
        let conn = setup_migrated_db();

        conn.execute(INSERT_CHILD_SQL, ("REG-0001", "Alice", "FEMALE", "ACTIVE"))
            .expect("first insert should succeed");

        let result = conn.execute(INSERT_CHILD_SQL, ("REG-0001", "Bob", "MALE", "ACTIVE"));
        assert!(
            result.is_err(),
            "inserting a duplicate registration_number should fail"
        );
    }

    #[test]
    fn invalid_status_is_rejected() {
        let conn = setup_migrated_db();

        let result = conn.execute(INSERT_CHILD_SQL, ("REG-0002", "Alice", "FEMALE", "UNKNOWN"));
        assert!(result.is_err(), "an invalid status value should be rejected");
    }

    #[test]
    fn invalid_gender_is_rejected() {
        let conn = setup_migrated_db();

        let result = conn.execute(INSERT_CHILD_SQL, ("REG-0003", "Alice", "OTHER", "ACTIVE"));
        assert!(result.is_err(), "an invalid gender value should be rejected");
    }

    #[test]
    fn migration_2_adds_the_expected_nullable_columns() {
        let conn = setup_migrated_db();

        let applied: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 2)",
                [],
                |row| row.get(0),
            )
            .expect("query schema_migrations");
        assert!(applied, "migration 2 should be recorded as applied");

        for column in ["primary_phone", "allergies", "medical_notes"] {
            let exists: bool = conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM pragma_table_info('children') WHERE name = ?1)",
                    [column],
                    |row| row.get(0),
                )
                .unwrap_or_else(|_| panic!("query pragma_table_info for {column}"));
            assert!(exists, "children.{column} should exist after migration 2");
        }
    }

    #[test]
    fn migration_2_preserves_rows_inserted_before_it_ran() {
        // Simulates an existing installation: apply only migration 1, insert a
        // row the old way, then run the full migration set (which will apply
        // migration 2 on top) and confirm the row is untouched and the new
        // columns default to NULL for it.
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        ensure_migrations_table(&conn).expect("create schema_migrations table");
        apply_migration(&mut conn, &MIGRATIONS[0]).expect("apply migration 1");

        conn.execute(INSERT_CHILD_SQL, ("REG-0004", "Alice", "FEMALE", "ACTIVE"))
            .expect("insert a pre-migration-2 child");

        run_pending_migrations(&mut conn).expect("run remaining migrations, including 2");

        let (first_name, primary_phone): (String, Option<String>) = conn
            .query_row(
                "SELECT first_name, primary_phone FROM children WHERE registration_number = 'REG-0004'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("existing child row should still be readable");

        assert_eq!(first_name, "Alice", "existing data must be preserved");
        assert_eq!(primary_phone, None, "new column should default to NULL for old rows");
    }

    #[test]
    fn migration_3_adds_the_expected_nullable_columns() {
        let conn = setup_migrated_db();

        let applied: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 3)",
                [],
                |row| row.get(0),
            )
            .expect("query schema_migrations");
        assert!(applied, "migration 3 should be recorded as applied");

        for column in ["medical_certificate_path", "medical_certificate_name"] {
            let exists: bool = conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM pragma_table_info('children') WHERE name = ?1)",
                    [column],
                    |row| row.get(0),
                )
                .unwrap_or_else(|_| panic!("query pragma_table_info for {column}"));
            assert!(exists, "children.{column} should exist after migration 3");
        }
    }

    #[test]
    fn migration_3_preserves_rows_inserted_before_it_ran() {
        // Simulates an existing installation on migrations 1+2 only: insert a
        // row, then run the full migration set (applying migration 3 on top)
        // and confirm the row and its registration number are untouched.
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        ensure_migrations_table(&conn).expect("create schema_migrations table");
        apply_migration(&mut conn, &MIGRATIONS[0]).expect("apply migration 1");
        apply_migration(&mut conn, &MIGRATIONS[1]).expect("apply migration 2");

        conn.execute(INSERT_CHILD_SQL, ("REG-0005", "Alice", "FEMALE", "ACTIVE"))
            .expect("insert a pre-migration-3 child");

        run_pending_migrations(&mut conn).expect("run remaining migrations, including 3");

        let (registration_number, certificate_path): (String, Option<String>) = conn
            .query_row(
                "SELECT registration_number, medical_certificate_path FROM children WHERE registration_number = 'REG-0005'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("existing child row should still be readable");

        assert_eq!(registration_number, "REG-0005", "registration number must be preserved");
        assert_eq!(certificate_path, None, "new column should default to NULL for old rows");
    }

    #[test]
    fn migration_4_creates_the_expected_schema() {
        let conn = setup_migrated_db();

        let applied: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 4)",
                [],
                |row| row.get(0),
            )
            .expect("query schema_migrations");
        assert!(applied, "migration 4 should be recorded as applied");

        for table in ["parents", "parent_documents", "child_parents"] {
            let exists: bool = conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
                    [table],
                    |row| row.get(0),
                )
                .unwrap_or_else(|_| panic!("query sqlite_master for {table}"));
            assert!(exists, "{table} table should exist after migration 4");
        }
    }

    #[test]
    fn migration_4_does_not_disturb_existing_children_rows() {
        let conn = setup_migrated_db();
        conn.execute(INSERT_CHILD_SQL, ("REG-0006", "Alice", "FEMALE", "ACTIVE"))
            .expect("insert a child after migration 4 has already run");

        let registration_number: String = conn
            .query_row(
                "SELECT registration_number FROM children WHERE registration_number = 'REG-0006'",
                [],
                |row| row.get(0),
            )
            .expect("children table must still work exactly as before");

        assert_eq!(registration_number, "REG-0006");
    }

    #[test]
    fn parent_documents_foreign_key_to_parents_is_enforced() {
        let conn = setup_migrated_db();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("enable foreign key enforcement for this test connection");

        let result = conn.execute(
            "INSERT INTO parent_documents (parent_id, document_type, file_path, created_at)
             VALUES (999, 'ID_CARD', 'documents/parents/999/id.pdf', '2026-01-01T00:00:00Z')",
            [],
        );

        assert!(
            result.is_err(),
            "inserting a parent_documents row with a non-existent parent_id should fail"
        );
    }

    #[test]
    fn child_parents_foreign_keys_are_enforced() {
        let conn = setup_migrated_db();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("enable foreign key enforcement for this test connection");

        let result = conn.execute(
            "INSERT INTO child_parents (child_id, parent_id, relation, created_at)
             VALUES (999, 999, 'Father', '2026-01-01T00:00:00Z')",
            [],
        );

        assert!(
            result.is_err(),
            "inserting a child_parents row with non-existent child_id/parent_id should fail"
        );
    }

    #[test]
    fn child_parents_rejects_a_duplicate_relation() {
        let conn = setup_migrated_db();
        conn.execute(INSERT_CHILD_SQL, ("REG-0007", "Alice", "FEMALE", "ACTIVE"))
            .expect("insert a child");
        conn.execute(
            "INSERT INTO parents (first_name, last_name, phone, created_at, updated_at)
             VALUES ('Jean', 'Doe', '0550000000', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        )
        .expect("insert a parent");

        let child_id: i64 = conn
            .query_row(
                "SELECT id FROM children WHERE registration_number = 'REG-0007'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let parent_id: i64 = conn
            .query_row("SELECT id FROM parents WHERE phone = '0550000000'", [], |row| row.get(0))
            .unwrap();

        conn.execute(
            "INSERT INTO child_parents (child_id, parent_id, relation, created_at)
             VALUES (?1, ?2, 'Father', '2026-01-01T00:00:00Z')",
            (child_id, parent_id),
        )
        .expect("first link should succeed");

        let result = conn.execute(
            "INSERT INTO child_parents (child_id, parent_id, relation, created_at)
             VALUES (?1, ?2, 'Father', '2026-01-01T00:00:00Z')",
            (child_id, parent_id),
        );

        assert!(
            result.is_err(),
            "linking the same child/parent/relation triple twice should fail"
        );
    }

    #[test]
    fn migration_5_creates_the_expected_schema() {
        let conn = setup_migrated_db();

        let applied: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 5)",
                [],
                |row| row.get(0),
            )
            .expect("query schema_migrations");
        assert!(applied, "migration 5 should be recorded as applied");

        let employees_exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'employees')",
                [],
                |row| row.get(0),
            )
            .expect("query sqlite_master");
        assert!(employees_exists, "employees table should exist after migration 5");
    }

    #[test]
    fn migration_5_does_not_disturb_existing_parents_rows() {
        let conn = setup_migrated_db();
        conn.execute(
            "INSERT INTO parents (first_name, last_name, phone, created_at, updated_at)
             VALUES ('Jean', 'Doe', '0550000000', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        )
        .expect("insert a parent after migration 5 has already run");

        let phone: String = conn
            .query_row("SELECT phone FROM parents WHERE phone = '0550000000'", [], |row| row.get(0))
            .expect("parents table must still work exactly as before");

        assert_eq!(phone, "0550000000");
    }

    #[test]
    fn invalid_employee_type_is_rejected() {
        let conn = setup_migrated_db();

        let result = conn.execute(
            "INSERT INTO employees (first_name, last_name, phone, employee_type, created_at, updated_at)
             VALUES ('Sara', 'Ben', '0550000000', 'NURSE', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        );

        assert!(result.is_err(), "an invalid employee_type value should be rejected");
    }

    #[test]
    fn every_documented_employee_type_is_accepted() {
        let conn = setup_migrated_db();

        for (index, employee_type) in ["TEACHER", "RECEPTION", "AIDE", "CLEANING", "DIRECTOR", "OTHER"]
            .iter()
            .enumerate()
        {
            let phone = format!("055000000{index}");
            let result = conn.execute(
                "INSERT INTO employees (first_name, last_name, phone, employee_type, created_at, updated_at)
                 VALUES ('Sara', 'Ben', ?1, ?2, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                (phone, employee_type),
            );
            assert!(result.is_ok(), "employee_type '{employee_type}' should be accepted");
        }
    }

    #[test]
    fn migration_6_adds_the_expected_nullable_columns_and_defaults() {
        let conn = setup_migrated_db();

        let applied: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 6)",
                [],
                |row| row.get(0),
            )
            .expect("query schema_migrations");
        assert!(applied, "migration 6 should be recorded as applied");

        for column in [
            "secondary_phone",
            "photo_path",
            "salary",
            "level",
            "hire_date",
            "status",
            "barcode_code",
            "identity_document_path",
            "identity_document_name",
            "diploma_path",
            "diploma_name",
        ] {
            let exists: bool = conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM pragma_table_info('employees') WHERE name = ?1)",
                    [column],
                    |row| row.get(0),
                )
                .unwrap_or_else(|_| panic!("query pragma_table_info for {column}"));
            assert!(exists, "employees.{column} should exist after migration 6");
        }
    }

    #[test]
    fn migration_6_preserves_rows_inserted_before_it_ran_and_defaults_their_status_to_active() {
        // Simulates an existing installation: apply only migrations 1-5,
        // insert an employee the old way, then run the full migration set
        // (applying migration 6 on top) and confirm the row is untouched
        // and the new `status` column defaults to ACTIVE for it.
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        ensure_migrations_table(&conn).expect("create schema_migrations table");
        for migration in &MIGRATIONS[0..5] {
            apply_migration(&mut conn, migration).expect("apply migrations 1-5");
        }

        conn.execute(
            "INSERT INTO employees (first_name, last_name, phone, employee_type, created_at, updated_at)
             VALUES ('Sara', 'Ben', '0550000000', 'TEACHER', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        )
        .expect("insert a pre-migration-6 employee");

        run_pending_migrations(&mut conn).expect("run remaining migrations, including 6");

        let (first_name, status, secondary_phone): (String, String, Option<String>) = conn
            .query_row(
                "SELECT first_name, status, secondary_phone FROM employees WHERE phone = '0550000000'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .expect("existing employee row should still be readable");

        assert_eq!(first_name, "Sara", "existing data must be preserved");
        assert_eq!(status, "ACTIVE", "existing rows should default to ACTIVE status");
        assert_eq!(secondary_phone, None, "new nullable column should default to NULL for old rows");
    }

    #[test]
    fn invalid_employee_status_is_rejected() {
        let conn = setup_migrated_db();

        let result = conn.execute(
            "INSERT INTO employees (first_name, last_name, phone, employee_type, status, created_at, updated_at)
             VALUES ('Sara', 'Ben', '0550000000', 'TEACHER', 'ON_LEAVE', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        );

        assert!(result.is_err(), "an invalid status value should be rejected");
    }

    #[test]
    fn duplicate_barcode_code_is_rejected() {
        let conn = setup_migrated_db();

        conn.execute(
            "INSERT INTO employees (first_name, last_name, phone, employee_type, barcode_code, created_at, updated_at)
             VALUES ('Sara', 'Ben', '0550000000', 'TEACHER', 'BADGE-001', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        )
        .expect("first insert with a barcode should succeed");

        let result = conn.execute(
            "INSERT INTO employees (first_name, last_name, phone, employee_type, barcode_code, created_at, updated_at)
             VALUES ('Ali', 'Kadi', '0551111111', 'TEACHER', 'BADGE-001', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        );

        assert!(result.is_err(), "inserting a duplicate barcode_code should fail");
    }

    #[test]
    fn multiple_employees_without_a_barcode_code_are_allowed() {
        let conn = setup_migrated_db();

        for (index, name) in ["Sara", "Ali"].iter().enumerate() {
            let phone = format!("055000000{index}");
            let result = conn.execute(
                "INSERT INTO employees (first_name, last_name, phone, employee_type, created_at, updated_at)
                 VALUES (?1, 'Ben', ?2, 'TEACHER', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                (name, phone),
            );
            assert!(result.is_ok(), "employees with no barcode_code (NULL) must not collide");
        }
    }

    fn insert_test_employee(conn: &Connection, phone: &str, employee_type: &str, status: &str) -> i64 {
        conn.execute(
            "INSERT INTO employees (first_name, last_name, phone, employee_type, status, created_at, updated_at)
             VALUES ('Sara', 'Ben', ?1, ?2, ?3, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            (phone, employee_type, status),
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    #[test]
    fn migration_7_creates_the_expected_schema() {
        let conn = setup_migrated_db();

        let applied: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 7)",
                [],
                |row| row.get(0),
            )
            .expect("query schema_migrations");
        assert!(applied, "migration 7 should be recorded as applied");

        let classes_exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'classes')",
                [],
                |row| row.get(0),
            )
            .expect("query sqlite_master");
        assert!(classes_exists, "classes table should exist after migration 7");
    }

    #[test]
    fn migration_7_does_not_disturb_existing_employees_rows() {
        let conn = setup_migrated_db();
        let employee_id = insert_test_employee(&conn, "0550000000", "TEACHER", "ACTIVE");

        let first_name: String = conn
            .query_row("SELECT first_name FROM employees WHERE id = ?1", [employee_id], |row| row.get(0))
            .expect("employees table must still work exactly as before");

        assert_eq!(first_name, "Sara");
    }

    #[test]
    fn classes_teacher_id_foreign_key_is_enforced() {
        let conn = setup_migrated_db();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("enable foreign key enforcement for this test connection");

        let result = conn.execute(
            "INSERT INTO classes (teacher_id, name, level, capacity, school_year, created_at, updated_at)
             VALUES (999, 'TAHDIRI 1', 'TAHDIRI', 20, '2026-2027', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        );

        assert!(
            result.is_err(),
            "inserting a classes row with a non-existent teacher_id should fail"
        );
    }

    #[test]
    fn classes_insert_succeeds_with_a_valid_teacher_id() {
        let conn = setup_migrated_db();
        let teacher_id = insert_test_employee(&conn, "0550000000", "TEACHER", "ACTIVE");

        let result = conn.execute(
            "INSERT INTO classes (teacher_id, name, level, capacity, school_year, created_at, updated_at)
             VALUES (?1, 'TAHDIRI 1', 'TAHDIRI', 20, '2026-2027', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [teacher_id],
        );

        assert!(result.is_ok(), "inserting a classes row with a valid teacher_id should succeed");
    }

    #[test]
    fn deleting_a_referenced_teacher_is_rejected() {
        let conn = setup_migrated_db();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("enable foreign key enforcement for this test connection");
        let teacher_id = insert_test_employee(&conn, "0550000000", "TEACHER", "ACTIVE");
        conn.execute(
            "INSERT INTO classes (teacher_id, name, level, capacity, school_year, created_at, updated_at)
             VALUES (?1, 'TAHDIRI 1', 'TAHDIRI', 20, '2026-2027', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [teacher_id],
        )
        .unwrap();

        let result = conn.execute("DELETE FROM employees WHERE id = ?1", [teacher_id]);

        assert!(
            result.is_err(),
            "deleting an employee who is still a class's responsible teacher should be rejected"
        );
    }

    #[test]
    fn migration_8_creates_the_expected_schema() {
        let conn = setup_migrated_db();

        let applied: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 8)",
                [],
                |row| row.get(0),
            )
            .expect("query schema_migrations");
        assert!(applied, "migration 8 should be recorded as applied");

        let class_id_exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info('children') WHERE name = 'class_id')",
                [],
                |row| row.get(0),
            )
            .expect("query pragma_table_info");
        assert!(class_id_exists, "children.class_id should exist after migration 8");
    }

    #[test]
    fn migration_8_preserves_existing_children_rows_with_a_null_class_id() {
        let conn = setup_migrated_db();
        conn.execute(INSERT_CHILD_SQL, ("REG-0008", "Alice", "FEMALE", "ACTIVE"))
            .expect("insert a child after migration 8 has already run");

        let (registration_number, class_id): (String, Option<i64>) = conn
            .query_row(
                "SELECT registration_number, class_id FROM children WHERE registration_number = 'REG-0008'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("existing child row should still be readable");

        assert_eq!(registration_number, "REG-0008");
        assert_eq!(class_id, None, "a child with no class assigned should have a NULL class_id");
    }

    #[test]
    fn children_class_id_foreign_key_is_enforced() {
        let conn = setup_migrated_db();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("enable foreign key enforcement for this test connection");
        conn.execute(INSERT_CHILD_SQL, ("REG-0009", "Alice", "FEMALE", "ACTIVE"))
            .unwrap();

        let result = conn.execute("UPDATE children SET class_id = 999 WHERE registration_number = 'REG-0009'", []);

        assert!(
            result.is_err(),
            "assigning a child to a non-existent class_id should fail"
        );
    }

    #[test]
    fn deleting_a_class_sets_its_children_class_id_to_null() {
        let conn = setup_migrated_db();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("enable foreign key enforcement for this test connection");
        let teacher_id = insert_test_employee(&conn, "0550000000", "TEACHER", "ACTIVE");
        conn.execute(
            "INSERT INTO classes (teacher_id, name, level, capacity, school_year, created_at, updated_at)
             VALUES (?1, 'TAHDIRI 1', 'TAHDIRI', 20, '2026-2027', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [teacher_id],
        )
        .unwrap();
        let class_id = conn.last_insert_rowid();
        conn.execute(INSERT_CHILD_SQL, ("REG-0010", "Alice", "FEMALE", "ACTIVE")).unwrap();
        conn.execute("UPDATE children SET class_id = ?1 WHERE registration_number = 'REG-0010'", [class_id])
            .unwrap();

        conn.execute("DELETE FROM classes WHERE id = ?1", [class_id]).unwrap();

        let remaining_class_id: Option<i64> = conn
            .query_row(
                "SELECT class_id FROM children WHERE registration_number = 'REG-0010'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(
            remaining_class_id, None,
            "deleting a class should set class_id to NULL on its children, not delete or block them"
        );
    }

    #[test]
    fn migration_9_creates_the_expected_schema() {
        let conn = setup_migrated_db();

        let applied: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 9)",
                [],
                |row| row.get(0),
            )
            .expect("query schema_migrations");
        assert!(applied, "migration 9 should be recorded as applied");

        for table in ["subscription_plans", "child_subscriptions"] {
            let exists: bool = conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
                    [table],
                    |row| row.get(0),
                )
                .unwrap_or_else(|_| panic!("query sqlite_master for {table}"));
            assert!(exists, "{table} table should exist after migration 9");
        }
    }

    #[test]
    fn migration_9_does_not_disturb_existing_children_rows() {
        let conn = setup_migrated_db();
        conn.execute(INSERT_CHILD_SQL, ("REG-0011", "Alice", "FEMALE", "ACTIVE"))
            .expect("insert a child after migration 9 has already run");

        let registration_number: String = conn
            .query_row(
                "SELECT registration_number FROM children WHERE registration_number = 'REG-0011'",
                [],
                |row| row.get(0),
            )
            .expect("children table must still work exactly as before");

        assert_eq!(registration_number, "REG-0011");
    }

    #[test]
    fn invalid_subscription_type_is_rejected() {
        let conn = setup_migrated_db();

        let result = conn.execute(
            "INSERT INTO subscription_plans (title, subscription_type, duration_days, price, created_at, updated_at)
             VALUES ('Abonnement Mensuel Standard', 'WEEKLY', 30, 8000.0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        );

        assert!(result.is_err(), "an invalid subscription_type value should be rejected");
    }

    #[test]
    fn every_documented_subscription_type_is_accepted() {
        let conn = setup_migrated_db();

        for (index, subscription_type) in ["MONTHLY", "QUARTERLY", "BIANNUAL", "ANNUAL", "OTHER"]
            .iter()
            .enumerate()
        {
            let result = conn.execute(
                "INSERT INTO subscription_plans (title, subscription_type, duration_days, price, created_at, updated_at)
                 VALUES (?1, ?2, 30, 8000.0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                (format!("Plan {index}"), subscription_type),
            );
            assert!(result.is_ok(), "subscription_type '{subscription_type}' should be accepted");
        }
    }

    #[test]
    fn subscription_plans_default_status_is_active() {
        let conn = setup_migrated_db();
        conn.execute(
            "INSERT INTO subscription_plans (title, subscription_type, duration_days, price, created_at, updated_at)
             VALUES ('Abonnement Mensuel Standard', 'MONTHLY', 30, 8000.0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();

        let status: String = conn
            .query_row("SELECT status FROM subscription_plans WHERE title = 'Abonnement Mensuel Standard'", [], |row| row.get(0))
            .unwrap();

        assert_eq!(status, "ACTIVE");
    }

    fn insert_test_subscription_plan(conn: &Connection) -> i64 {
        conn.execute(
            "INSERT INTO subscription_plans (title, subscription_type, duration_days, price, created_at, updated_at)
             VALUES ('Abonnement Mensuel Standard', 'MONTHLY', 30, 8000.0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    #[test]
    fn child_subscriptions_child_id_foreign_key_is_enforced() {
        let conn = setup_migrated_db();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("enable foreign key enforcement for this test connection");
        let subscription_id = insert_test_subscription_plan(&conn);

        let result = conn.execute(
            "INSERT INTO child_subscriptions (child_id, subscription_id, start_date, end_date, created_at, updated_at)
             VALUES (999, ?1, '2026-09-01', '2026-09-30', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [subscription_id],
        );

        assert!(
            result.is_err(),
            "inserting a child_subscriptions row with a non-existent child_id should fail"
        );
    }

    #[test]
    fn child_subscriptions_subscription_id_foreign_key_is_enforced() {
        let conn = setup_migrated_db();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("enable foreign key enforcement for this test connection");
        conn.execute(INSERT_CHILD_SQL, ("REG-0012", "Alice", "FEMALE", "ACTIVE"))
            .unwrap();
        let child_id: i64 = conn
            .query_row("SELECT id FROM children WHERE registration_number = 'REG-0012'", [], |row| row.get(0))
            .unwrap();

        let result = conn.execute(
            "INSERT INTO child_subscriptions (child_id, subscription_id, start_date, end_date, created_at, updated_at)
             VALUES (?1, 999, '2026-09-01', '2026-09-30', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [child_id],
        );

        assert!(
            result.is_err(),
            "inserting a child_subscriptions row with a non-existent subscription_id should fail"
        );
    }

    #[test]
    fn deleting_a_child_cascades_to_its_subscriptions() {
        let conn = setup_migrated_db();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("enable foreign key enforcement for this test connection");
        conn.execute(INSERT_CHILD_SQL, ("REG-0013", "Alice", "FEMALE", "ACTIVE"))
            .unwrap();
        let child_id: i64 = conn
            .query_row("SELECT id FROM children WHERE registration_number = 'REG-0013'", [], |row| row.get(0))
            .unwrap();
        let subscription_id = insert_test_subscription_plan(&conn);
        conn.execute(
            "INSERT INTO child_subscriptions (child_id, subscription_id, start_date, end_date, created_at, updated_at)
             VALUES (?1, ?2, '2026-09-01', '2026-09-30', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            (child_id, subscription_id),
        )
        .unwrap();

        conn.execute("DELETE FROM children WHERE id = ?1", [child_id]).unwrap();

        let remaining: i64 = conn
            .query_row("SELECT COUNT(*) FROM child_subscriptions WHERE child_id = ?1", [child_id], |row| row.get(0))
            .unwrap();
        assert_eq!(remaining, 0, "deleting a child should cascade-delete its child_subscriptions rows");
    }

    #[test]
    fn deleting_a_referenced_subscription_plan_is_rejected() {
        let conn = setup_migrated_db();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("enable foreign key enforcement for this test connection");
        conn.execute(INSERT_CHILD_SQL, ("REG-0014", "Alice", "FEMALE", "ACTIVE"))
            .unwrap();
        let child_id: i64 = conn
            .query_row("SELECT id FROM children WHERE registration_number = 'REG-0014'", [], |row| row.get(0))
            .unwrap();
        let subscription_id = insert_test_subscription_plan(&conn);
        conn.execute(
            "INSERT INTO child_subscriptions (child_id, subscription_id, start_date, end_date, created_at, updated_at)
             VALUES (?1, ?2, '2026-09-01', '2026-09-30', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            (child_id, subscription_id),
        )
        .unwrap();

        let result = conn.execute("DELETE FROM subscription_plans WHERE id = ?1", [subscription_id]);

        assert!(
            result.is_err(),
            "deleting a subscription plan that a child is subscribed to should be rejected"
        );
    }

    #[test]
    fn invalid_child_subscription_status_is_rejected() {
        let conn = setup_migrated_db();
        conn.execute(INSERT_CHILD_SQL, ("REG-0015", "Alice", "FEMALE", "ACTIVE"))
            .unwrap();
        let child_id: i64 = conn
            .query_row("SELECT id FROM children WHERE registration_number = 'REG-0015'", [], |row| row.get(0))
            .unwrap();
        let subscription_id = insert_test_subscription_plan(&conn);

        let result = conn.execute(
            "INSERT INTO child_subscriptions (child_id, subscription_id, start_date, end_date, status, created_at, updated_at)
             VALUES (?1, ?2, '2026-09-01', '2026-09-30', 'EXPIRED', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            (child_id, subscription_id),
        );

        assert!(result.is_err(), "an invalid child_subscriptions status value should be rejected");
    }

    #[test]
    fn migration_10_creates_the_expected_schema() {
        let conn = setup_migrated_db();

        let applied: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 10)",
                [],
                |row| row.get(0),
            )
            .expect("query schema_migrations");
        assert!(applied, "migration 10 should be recorded as applied");

        let table_exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'creche_settings')",
                [],
                |row| row.get(0),
            )
            .expect("query sqlite_master");
        assert!(table_exists, "creche_settings table should exist after migration 10");
    }

    #[test]
    fn migration_10_does_not_disturb_existing_children_rows() {
        let conn = setup_migrated_db();
        conn.execute(INSERT_CHILD_SQL, ("REG-0016", "Alice", "FEMALE", "ACTIVE"))
            .expect("insert a child after migration 10 has already run");

        let registration_number: String = conn
            .query_row(
                "SELECT registration_number FROM children WHERE registration_number = 'REG-0016'",
                [],
                |row| row.get(0),
            )
            .expect("children table must still work exactly as before");

        assert_eq!(registration_number, "REG-0016");
    }

    #[test]
    fn creche_settings_requires_a_name() {
        let conn = setup_migrated_db();

        let result = conn.execute(
            "INSERT INTO creche_settings (id, name, created_at, updated_at)
             VALUES (1, NULL, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        );

        assert!(result.is_err(), "inserting a creche_settings row with no name should be rejected");
    }

    #[test]
    fn creche_settings_allows_every_other_field_to_be_null() {
        let conn = setup_migrated_db();

        let result = conn.execute(
            "INSERT INTO creche_settings (id, name, created_at, updated_at)
             VALUES (1, 'Crèche Ali Wa Meriem', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        );

        assert!(result.is_ok(), "a creche_settings row with only a name should be accepted");
    }

    #[test]
    fn migration_11_creates_the_expected_schema() {
        let conn = setup_migrated_db();

        let applied: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 11)",
                [],
                |row| row.get(0),
            )
            .expect("query schema_migrations");
        assert!(applied, "migration 11 should be recorded as applied");

        for table in ["financial_categories", "financial_transactions"] {
            let exists: bool = conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
                    [table],
                    |row| row.get(0),
                )
                .unwrap_or_else(|_| panic!("query sqlite_master for {table}"));
            assert!(exists, "{table} table should exist after migration 11");
        }

        for column in ["paid_amount", "remaining_amount", "payment_status"] {
            let exists: bool = conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM pragma_table_info('child_subscriptions') WHERE name = ?1)",
                    [column],
                    |row| row.get(0),
                )
                .unwrap_or_else(|_| panic!("query pragma_table_info for {column}"));
            assert!(exists, "child_subscriptions.{column} should exist after migration 11");
        }
    }

    #[test]
    fn migration_11_does_not_disturb_existing_children_rows() {
        let conn = setup_migrated_db();
        conn.execute(INSERT_CHILD_SQL, ("REG-0017", "Alice", "FEMALE", "ACTIVE"))
            .expect("insert a child after migration 11 has already run");

        let registration_number: String = conn
            .query_row(
                "SELECT registration_number FROM children WHERE registration_number = 'REG-0017'",
                [],
                |row| row.get(0),
            )
            .expect("children table must still work exactly as before");

        assert_eq!(registration_number, "REG-0017");
    }

    #[test]
    fn financial_categories_are_seeded_with_the_expected_defaults() {
        let conn = setup_migrated_db();

        let total: i64 = conn
            .query_row("SELECT COUNT(*) FROM financial_categories", [], |row| row.get(0))
            .expect("count financial_categories rows");
        assert_eq!(total, 7, "the 7 suggested default categories should be seeded");

        let first_category_name: String = conn
            .query_row("SELECT name FROM financial_categories WHERE id = 1", [], |row| row.get(0))
            .expect("category id 1 should exist");
        assert_eq!(
            first_category_name, "Abonnement enfant",
            "category id 1 must be 'Abonnement enfant' — code relies on this exact seeded id"
        );
    }

    #[test]
    fn invalid_financial_category_type_is_rejected() {
        let conn = setup_migrated_db();

        let result = conn.execute(
            "INSERT INTO financial_categories (name, type, created_at, updated_at)
             VALUES ('Divers', 'UNKNOWN', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        );

        assert!(result.is_err(), "an invalid financial_categories.type value should be rejected");
    }

    #[test]
    fn invalid_financial_transaction_type_is_rejected() {
        let conn = setup_migrated_db();

        let result = conn.execute(
            "INSERT INTO financial_transactions (type, amount, entry_date, source_type, created_at, updated_at)
             VALUES ('UNKNOWN', 100.0, '2026-01-01', 'OTHER', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        );

        assert!(result.is_err(), "an invalid financial_transactions.type value should be rejected");
    }

    #[test]
    fn financial_transaction_amount_must_be_positive() {
        let conn = setup_migrated_db();

        let result = conn.execute(
            "INSERT INTO financial_transactions (type, amount, entry_date, source_type, created_at, updated_at)
             VALUES ('REVENUE', 0.0, '2026-01-01', 'OTHER', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        );

        assert!(result.is_err(), "a zero or negative financial_transactions.amount should be rejected");
    }

    #[test]
    fn financial_transaction_accepts_every_documented_source_type_and_payment_method() {
        let conn = setup_migrated_db();

        for (index, source_type) in ["CHILD_SUBSCRIPTION", "EMPLOYEE_PAYMENT", "OTHER"].iter().enumerate() {
            let result = conn.execute(
                "INSERT INTO financial_transactions (type, amount, entry_date, source_type, payment_method, created_at, updated_at)
                 VALUES ('REVENUE', ?1, '2026-01-01', ?2, 'CASH', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                (100.0 + index as f64, source_type),
            );
            assert!(result.is_ok(), "source_type '{source_type}' should be accepted");
        }

        for payment_method in ["CASH", "BANK_TRANSFER", "CARD", "OTHER"] {
            let result = conn.execute(
                "INSERT INTO financial_transactions (type, amount, entry_date, source_type, payment_method, created_at, updated_at)
                 VALUES ('EXPENSE', 50.0, '2026-01-01', 'OTHER', ?1, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                [payment_method],
            );
            assert!(result.is_ok(), "payment_method '{payment_method}' should be accepted");
        }
    }

    #[test]
    fn migration_11_backfills_existing_child_subscriptions_as_unpaid() {
        // Simulates an installation already on migrations 1-10: create a
        // child, a plan, and a child_subscription with a real
        // `amount_paid` (the old, pre-Phase-10.7 "Total final" column)
        // the old way, then run migration 11 on top and confirm the new
        // payment-tracking columns were backfilled correctly — never
        // assumed paid, per this migration's own documented decision.
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        ensure_migrations_table(&conn).expect("create schema_migrations table");
        for migration in &MIGRATIONS[0..10] {
            apply_migration(&mut conn, migration).expect("apply migrations 1-10");
        }

        conn.execute(INSERT_CHILD_SQL, ("REG-0018", "Alice", "FEMALE", "ACTIVE"))
            .expect("insert a child on migrations 1-10 only");
        let child_id: i64 = conn
            .query_row("SELECT id FROM children WHERE registration_number = 'REG-0018'", [], |row| row.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO subscription_plans (title, subscription_type, duration_days, price, created_at, updated_at)
             VALUES ('Mensuel', 'MONTHLY', 30, 12000.0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();
        let subscription_id: i64 = conn
            .query_row("SELECT id FROM subscription_plans WHERE title = 'Mensuel'", [], |row| row.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO child_subscriptions (child_id, subscription_id, start_date, end_date, amount_paid, created_at, updated_at)
             VALUES (?1, ?2, '2026-09-01', '2026-10-01', 12000.0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            (child_id, subscription_id),
        )
        .expect("insert a pre-Phase-10.7 child_subscription with a final amount");

        run_pending_migrations(&mut conn).expect("run remaining migrations, including 11");

        let (paid_amount, remaining_amount, payment_status): (f64, f64, String) = conn
            .query_row(
                "SELECT paid_amount, remaining_amount, payment_status FROM child_subscriptions WHERE child_id = ?1",
                [child_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .expect("backfilled columns should be readable");

        assert_eq!(paid_amount, 0.0, "a pre-existing row must start with paid_amount = 0");
        assert_eq!(remaining_amount, 12000.0, "remaining_amount must equal the existing amount_paid (final total)");
        assert_eq!(payment_status, "UNPAID", "a pre-existing row must be backfilled as UNPAID, never assumed paid");
    }

    #[test]
    fn creche_settings_rejects_a_second_row_at_the_same_singleton_id() {
        let conn = setup_migrated_db();
        conn.execute(
            "INSERT INTO creche_settings (id, name, created_at, updated_at)
             VALUES (1, 'Crèche Ali Wa Meriem', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();

        let result = conn.execute(
            "INSERT INTO creche_settings (id, name, created_at, updated_at)
             VALUES (1, 'Une Autre Crèche', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        );

        assert!(
            result.is_err(),
            "a second row at the same singleton id should be rejected by the PRIMARY KEY constraint"
        );
    }

    #[test]
    fn migration_12_creates_the_expected_schema() {
        let conn = setup_migrated_db();

        let applied: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 12)",
                [],
                |row| row.get(0),
            )
            .expect("query schema_migrations");
        assert!(applied, "migration 12 should be recorded as applied");

        let table_exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'attendance_records')",
                [],
                |row| row.get(0),
            )
            .expect("query sqlite_master");
        assert!(table_exists, "attendance_records table should exist after migration 12");
    }

    #[test]
    fn migration_12_does_not_disturb_existing_children_rows() {
        let conn = setup_migrated_db();
        conn.execute(INSERT_CHILD_SQL, ("REG-0019", "Alice", "FEMALE", "ACTIVE"))
            .expect("insert a child after migration 12 has already run");

        let registration_number: String = conn
            .query_row(
                "SELECT registration_number FROM children WHERE registration_number = 'REG-0019'",
                [],
                |row| row.get(0),
            )
            .expect("children table must still work exactly as before");

        assert_eq!(registration_number, "REG-0019");
    }

    #[test]
    fn invalid_attendance_status_is_rejected() {
        let conn = setup_migrated_db();
        conn.execute(INSERT_CHILD_SQL, ("REG-0020", "Alice", "FEMALE", "ACTIVE")).unwrap();
        let child_id: i64 = conn
            .query_row("SELECT id FROM children WHERE registration_number = 'REG-0020'", [], |row| row.get(0))
            .unwrap();

        let result = conn.execute(
            "INSERT INTO attendance_records (child_id, date, status, method, created_at, updated_at)
             VALUES (?1, '2026-09-01', 'UNKNOWN', 'MANUAL', '2026-09-01T00:00:00Z', '2026-09-01T00:00:00Z')",
            [child_id],
        );

        assert!(result.is_err(), "an invalid attendance_records.status value should be rejected");
    }

    #[test]
    fn invalid_attendance_method_is_rejected() {
        let conn = setup_migrated_db();
        conn.execute(INSERT_CHILD_SQL, ("REG-0021", "Alice", "FEMALE", "ACTIVE")).unwrap();
        let child_id: i64 = conn
            .query_row("SELECT id FROM children WHERE registration_number = 'REG-0021'", [], |row| row.get(0))
            .unwrap();

        let result = conn.execute(
            "INSERT INTO attendance_records (child_id, date, status, method, created_at, updated_at)
             VALUES (?1, '2026-09-01', 'PRESENT', 'QR_CODE', '2026-09-01T00:00:00Z', '2026-09-01T00:00:00Z')",
            [child_id],
        );

        assert!(result.is_err(), "an invalid attendance_records.method value should be rejected");
    }

    #[test]
    fn every_documented_attendance_status_and_method_is_accepted() {
        let conn = setup_migrated_db();
        conn.execute(INSERT_CHILD_SQL, ("REG-0022", "Alice", "FEMALE", "ACTIVE")).unwrap();
        let child_id: i64 = conn
            .query_row("SELECT id FROM children WHERE registration_number = 'REG-0022'", [], |row| row.get(0))
            .unwrap();

        for (index, status) in ["PRESENT", "ABSENT", "LATE", "EXCUSED"].iter().enumerate() {
            let date = format!("2026-09-{:02}", index + 1);
            let result = conn.execute(
                "INSERT INTO attendance_records (child_id, date, status, method, created_at, updated_at)
                 VALUES (?1, ?2, ?3, 'MANUAL', '2026-09-01T00:00:00Z', '2026-09-01T00:00:00Z')",
                (child_id, date, status),
            );
            assert!(result.is_ok(), "status '{status}' should be accepted");
        }

        for (index, method) in ["MANUAL", "BARCODE"].iter().enumerate() {
            let date = format!("2026-10-{:02}", index + 1);
            let result = conn.execute(
                "INSERT INTO attendance_records (child_id, date, status, method, created_at, updated_at)
                 VALUES (?1, ?2, 'PRESENT', ?3, '2026-09-01T00:00:00Z', '2026-09-01T00:00:00Z')",
                (child_id, date, method),
            );
            assert!(result.is_ok(), "method '{method}' should be accepted");
        }
    }

    #[test]
    fn attendance_records_rejects_a_duplicate_child_and_date() {
        let conn = setup_migrated_db();
        conn.execute(INSERT_CHILD_SQL, ("REG-0023", "Alice", "FEMALE", "ACTIVE")).unwrap();
        let child_id: i64 = conn
            .query_row("SELECT id FROM children WHERE registration_number = 'REG-0023'", [], |row| row.get(0))
            .unwrap();

        conn.execute(
            "INSERT INTO attendance_records (child_id, date, status, method, created_at, updated_at)
             VALUES (?1, '2026-09-01', 'PRESENT', 'MANUAL', '2026-09-01T00:00:00Z', '2026-09-01T00:00:00Z')",
            [child_id],
        )
        .expect("first attendance record for this child/date should succeed");

        let result = conn.execute(
            "INSERT INTO attendance_records (child_id, date, status, method, created_at, updated_at)
             VALUES (?1, '2026-09-01', 'ABSENT', 'MANUAL', '2026-09-01T00:00:00Z', '2026-09-01T00:00:00Z')",
            [child_id],
        );

        assert!(
            result.is_err(),
            "a second attendance_records row for the same child_id/date should be rejected by the unique index"
        );
    }

    #[test]
    fn attendance_records_child_id_foreign_key_is_enforced() {
        let conn = setup_migrated_db();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("enable foreign key enforcement for this test connection");

        let result = conn.execute(
            "INSERT INTO attendance_records (child_id, date, status, method, created_at, updated_at)
             VALUES (999, '2026-09-01', 'PRESENT', 'MANUAL', '2026-09-01T00:00:00Z', '2026-09-01T00:00:00Z')",
            [],
        );

        assert!(
            result.is_err(),
            "inserting an attendance_records row with a non-existent child_id should fail"
        );
    }

    #[test]
    fn attendance_records_class_id_foreign_key_is_enforced() {
        let conn = setup_migrated_db();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("enable foreign key enforcement for this test connection");
        conn.execute(INSERT_CHILD_SQL, ("REG-0024", "Alice", "FEMALE", "ACTIVE")).unwrap();
        let child_id: i64 = conn
            .query_row("SELECT id FROM children WHERE registration_number = 'REG-0024'", [], |row| row.get(0))
            .unwrap();

        let result = conn.execute(
            "INSERT INTO attendance_records (child_id, class_id, date, status, method, created_at, updated_at)
             VALUES (?1, 999, '2026-09-01', 'PRESENT', 'MANUAL', '2026-09-01T00:00:00Z', '2026-09-01T00:00:00Z')",
            [child_id],
        );

        assert!(
            result.is_err(),
            "inserting an attendance_records row with a non-existent class_id should fail"
        );
    }

    #[test]
    fn migration_13_creates_the_expected_schema() {
        let conn = setup_migrated_db();

        let applied: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 13)",
                [],
                |row| row.get(0),
            )
            .expect("query schema_migrations");
        assert!(applied, "migration 13 should be recorded as applied");

        let day_type_exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info('subscription_plans') WHERE name = 'day_type')",
                [],
                |row| row.get(0),
            )
            .expect("query pragma_table_info for subscription_plans");
        assert!(day_type_exists, "subscription_plans.day_type should exist after migration 13");

        let check_out_time_exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info('attendance_records') WHERE name = 'check_out_time')",
                [],
                |row| row.get(0),
            )
            .expect("query pragma_table_info for attendance_records");
        assert!(check_out_time_exists, "attendance_records.check_out_time should exist after migration 13");
    }

    #[test]
    fn invalid_subscription_plan_day_type_is_rejected() {
        let conn = setup_migrated_db();

        let result = conn.execute(
            "INSERT INTO subscription_plans (title, subscription_type, duration_days, price, day_type, created_at, updated_at)
             VALUES ('Mensuel', 'MONTHLY', 30, 8000.0, 'UNKNOWN', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        );

        assert!(result.is_err(), "an invalid subscription_plans.day_type value should be rejected");
    }

    #[test]
    fn every_documented_day_type_is_accepted() {
        let conn = setup_migrated_db();

        for (index, day_type) in ["HALF_DAY", "FULL_DAY"].iter().enumerate() {
            let result = conn.execute(
                "INSERT INTO subscription_plans (title, subscription_type, duration_days, price, day_type, created_at, updated_at)
                 VALUES (?1, 'MONTHLY', 30, 8000.0, ?2, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                (format!("Plan {index}"), day_type),
            );
            assert!(result.is_ok(), "day_type '{day_type}' should be accepted");
        }
    }

    #[test]
    fn migration_13_backfills_existing_subscription_plans_as_full_day() {
        // Simulates an installation already on migrations 1-12: create a
        // subscription plan the old way (no `day_type` column yet), then
        // run migration 13 on top and confirm it was backfilled to
        // FULL_DAY — the documented, safe default (see migration
        // 0013's own note on why FULL_DAY, not HALF_DAY, was chosen).
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        ensure_migrations_table(&conn).expect("create schema_migrations table");
        for migration in &MIGRATIONS[0..12] {
            apply_migration(&mut conn, migration).expect("apply migrations 1-12");
        }

        conn.execute(
            "INSERT INTO subscription_plans (title, subscription_type, duration_days, price, created_at, updated_at)
             VALUES ('Mensuel Historique', 'MONTHLY', 30, 8000.0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        )
        .expect("insert a pre-Phase-11.1 subscription plan with no day_type column");

        run_pending_migrations(&mut conn).expect("run remaining migrations, including 13");

        let day_type: String = conn
            .query_row(
                "SELECT day_type FROM subscription_plans WHERE title = 'Mensuel Historique'",
                [],
                |row| row.get(0),
            )
            .expect("backfilled day_type should be readable");

        assert_eq!(day_type, "FULL_DAY", "a pre-existing plan must be backfilled as FULL_DAY, never assumed HALF_DAY");
    }

    #[test]
    fn attendance_records_check_out_time_defaults_to_null() {
        let conn = setup_migrated_db();
        conn.execute(INSERT_CHILD_SQL, ("REG-0025", "Alice", "FEMALE", "ACTIVE")).unwrap();
        let child_id: i64 = conn
            .query_row("SELECT id FROM children WHERE registration_number = 'REG-0025'", [], |row| row.get(0))
            .unwrap();

        conn.execute(
            "INSERT INTO attendance_records (child_id, date, status, method, created_at, updated_at)
             VALUES (?1, '2026-09-01', 'PRESENT', 'BARCODE', '2026-09-01T00:00:00Z', '2026-09-01T00:00:00Z')",
            [child_id],
        )
        .expect("insert an attendance record without specifying check_out_time");

        let check_out_time: Option<String> = conn
            .query_row(
                "SELECT check_out_time FROM attendance_records WHERE child_id = ?1",
                [child_id],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(check_out_time, None, "check_out_time should default to NULL when not supplied");
    }

    // --- Migration 0019 (Expense Management, Phase 18) ---

    #[test]
    fn migration_19_upgrades_an_existing_database_without_touching_its_data() {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        ensure_migrations_table(&conn).unwrap();
        for migration in MIGRATIONS.iter().filter(|migration| migration.version <= 18) {
            apply_migration(&mut conn, migration).unwrap();
        }
        conn.execute(
            "INSERT INTO financial_transactions (type, category_id, amount, entry_date, source_type, created_at, updated_at)
             VALUES ('REVENUE', 3, 7000.0, '2026-02-01', 'OTHER', '2026-02-01T00:00:00Z', '2026-02-01T00:00:00Z'),
                    ('EXPENSE', 6, 1500.0, '2026-02-02', 'OTHER', '2026-02-02T00:00:00Z', '2026-02-02T00:00:00Z')",
            [],
        )
        .unwrap();

        run_pending_migrations(&mut conn).expect("migration 19 applies on top of a populated database");

        let statuses: Vec<String> = conn
            .prepare("SELECT status FROM financial_transactions ORDER BY id")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(statuses, vec!["ACTIVE", "ACTIVE"], "every pre-existing row is backfilled ACTIVE");
        let amounts: f64 = conn.query_row("SELECT SUM(amount) FROM financial_transactions", [], |row| row.get(0)).unwrap();
        assert_eq!(amounts, 8500.0);
        let inactive: i64 = conn.query_row("SELECT COUNT(*) FROM financial_categories WHERE is_active = 0", [], |row| row.get(0)).unwrap();
        assert_eq!(inactive, 0, "every existing category stays active");
        let violations: i64 = conn.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| row.get(0)).unwrap();
        assert_eq!(violations, 0);
    }

    #[test]
    fn migration_19_is_idempotent_on_a_second_startup() {
        let mut conn = setup_migrated_db();
        run_pending_migrations(&mut conn).expect("a second run applies nothing and succeeds");
        let applied: i64 = conn.query_row("SELECT COUNT(*) FROM schema_migrations WHERE version = 19", [], |row| row.get(0)).unwrap();
        assert_eq!(applied, 1);
        assert_eq!(count(), 20);
    }

    #[test]
    fn migration_19_rejects_an_invalid_status_and_a_case_insensitive_duplicate_category() {
        let conn = setup_migrated_db();
        let bad_status = conn.execute(
            "INSERT INTO financial_transactions (type, amount, entry_date, source_type, status, created_at, updated_at)
             VALUES ('EXPENSE', 10.0, '2026-02-02', 'OTHER', 'DELETED', 'x', 'x')",
            [],
        );
        assert!(bad_status.is_err());
        let duplicate = conn.execute(
            "INSERT INTO financial_categories (name, type, created_at, updated_at) VALUES ('LOYER', 'EXPENSE', 'x', 'x')",
            [],
        );
        assert!(duplicate.is_err(), "the unique index is the real guarantee against duplicate category names");
        let other_side = conn.execute(
            "INSERT INTO financial_categories (name, type, created_at, updated_at) VALUES ('Loyer', 'REVENUE', 'x', 'x')",
            [],
        );
        assert!(other_side.is_ok(), "the same name is allowed on the other side");
    }

    // --- Migration 0020 (Cash Register, Phase 19) ---

    fn migrated_to(version: i32) -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        ensure_migrations_table(&conn).unwrap();
        for migration in MIGRATIONS.iter().filter(|migration| migration.version <= version) {
            apply_migration(&mut conn, migration).unwrap();
        }
        conn
    }

    #[test]
    fn migration_20_upgrades_a_populated_database_without_touching_it() {
        let mut conn = migrated_to(19);
        conn.execute(
            "INSERT INTO financial_transactions (type, category_id, amount, entry_date, source_type, payment_method, created_at, updated_at)
             VALUES ('REVENUE', 3, 7000.0, '2026-02-01', 'OTHER', 'CASH', 'x', 'x')",
            [],
        )
        .unwrap();

        run_pending_migrations(&mut conn).expect("migration 20 applies on top of a populated database");

        let amount: f64 = conn.query_row("SELECT amount FROM financial_transactions", [], |row| row.get(0)).unwrap();
        assert_eq!(amount, 7000.0);
        let sessions: i64 = conn.query_row("SELECT COUNT(*) FROM cash_sessions", [], |row| row.get(0)).unwrap();
        assert_eq!(sessions, 0, "no session is invented for existing cash rows");
        let violations: i64 = conn.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| row.get(0)).unwrap();
        assert_eq!(violations, 0);
        let applied: i64 = conn.query_row("SELECT COUNT(*) FROM schema_migrations WHERE version = 20", [], |row| row.get(0)).unwrap();
        assert_eq!(applied, 1);
        run_pending_migrations(&mut conn).expect("a second startup applies nothing and succeeds");
        assert_eq!(count(), 20);
    }

    #[test]
    fn migration_20_rolls_back_completely_if_it_fails() {
        let mut conn = migrated_to(19);
        // A pre-existing object with a clashing name makes the migration fail midway.
        conn.execute_batch("CREATE TABLE cash_movements (id INTEGER PRIMARY KEY);").unwrap();

        let result = run_pending_migrations(&mut conn);

        assert!(result.is_err());
        let recorded: i64 = conn.query_row("SELECT COUNT(*) FROM schema_migrations WHERE version = 20", [], |row| row.get(0)).unwrap();
        assert_eq!(recorded, 0, "a failed migration is not recorded as applied");
        let sessions_table: i64 = conn.query_row("SELECT COUNT(*) FROM sqlite_master WHERE name = 'cash_sessions'", [], |row| row.get(0)).unwrap();
        assert_eq!(sessions_table, 0, "and leaves no half-created schema behind");
    }

    #[test]
    fn migration_20_enforces_its_constraints() {
        let conn = setup_migrated_db();
        conn.execute("INSERT INTO users (full_name, username, password_hash, role, is_active, created_at, updated_at) VALUES ('A', 'a', 'h', 'ADMIN', 1, 'x', 'x')", []).unwrap();
        let session = |status: &str, amount: f64| {
            conn.execute(
                "INSERT INTO cash_sessions (status, opened_at, opened_by_user_id, opened_by_name, opening_amount, created_at, updated_at) VALUES (?1, 'x', 1, 'A', ?2, 'x', 'x')",
                rusqlite::params![status, amount],
            )
        };
        assert!(session("OPEN", -1.0).is_err(), "negative opening amount");
        assert!(session("PAUSED", 0.0).is_err(), "unknown status");
        assert!(session("CLOSED", 0.0).is_err(), "a CLOSED row must carry its closing figures");
        assert!(session("OPEN", 0.0).is_ok());
        let movement = |kind: &str, direction: &str, amount: f64, ftx: Option<i64>| {
            conn.execute(
                "INSERT INTO cash_movements (session_id, movement_type, direction, amount, financial_transaction_id, status, occurred_at, created_by_user_id, created_by_name, created_at, updated_at)
                 VALUES (1, ?1, ?2, ?3, ?4, 'ACTIVE', 'x', 1, 'A', 'x', 'x')",
                rusqlite::params![kind, direction, amount, ftx],
            )
        };
        assert!(movement("DEPOSIT", "IN", 0.0, None).is_err(), "amount must be positive");
        assert!(movement("DEPOSIT", "OUT", 5.0, None).is_err(), "direction must match the type");
        assert!(movement("PAYMENT_CASH_IN", "IN", 5.0, None).is_err(), "an automatic movement needs its source transaction");
        assert!(movement("DEPOSIT", "IN", 5.0, Some(1)).is_err(), "a manual movement has no source transaction");
        assert!(movement("DEPOSIT", "IN", 5.0, None).is_ok());
    }
}
