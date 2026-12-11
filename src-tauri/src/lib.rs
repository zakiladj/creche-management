mod auth;
mod commands;
mod config;
mod database;
mod error;
mod models;
mod repositories;
mod services;

use std::time::Duration;

use tauri::Manager;

/// How often the "while the application remains open" scheduler check
/// runs (Phase 17) — a lightweight periodic wake-up, never a busy
/// loop: at this cadence a weekly-interval backup is detected within
/// at most an hour of becoming due, which is more than precise enough
/// for a once-a-week operation, and cheap enough to run for the
/// lifetime of the application with no measurable resource cost on
/// the target hardware.
const BACKUP_SCHEDULER_CHECK_INTERVAL: Duration = Duration::from_secs(60 * 60);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_local_data_dir = commands::child_commands::resolve_app_local_data_dir(app.handle())
                .map_err(|err| format!("could not resolve the application data directory: {err}"))?;

            // Phase 17: activates (or safely rolls back) any backup
            // restore staged on a previous run — must happen *before*
            // `database::init` ever opens a connection, since this is
            // the only moment this application considers it safe to
            // replace `database/`/`media/`/`documents/` wholesale.
            if let Err(err) = services::backup_service::recover_or_activate_pending_restore(&app_local_data_dir) {
                eprintln!("[backup] startup restore recovery failed: {err}");
                return Err(err.into());
            }

            match database::init(app.handle()) {
                Ok(db_state) => {
                    app.manage(db_state);
                    app.manage(auth::AuthState::new());
                    app.manage(services::backup_service::BackupRunningState::new());

                    {
                        // Crash-recovery sweep for any backup that was
                        // itself mid-run when the application last
                        // closed unexpectedly (distinct from the
                        // restore-activation check above, which
                        // concerns a *restore*, not a *backup*).
                        let db_state = app.state::<database::DbState>();
                        let lock_result = db_state.0.lock();
                        if let Ok(conn) = lock_result {
                            if let Err(err) = repositories::backup_repository::mark_interrupted_runs(&conn) {
                                eprintln!("[backup] failed to sweep interrupted backup runs: {err}");
                            }
                        }
                    }

                    let scheduler_app_handle = app.handle().clone();
                    std::thread::spawn(move || run_backup_scheduler_loop(scheduler_app_handle));

                    Ok(())
                }
                Err(err) => {
                    eprintln!("[database] initialization failed: {err}");
                    Err(err.into())
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::audit_commands::list_audit_logs_command,
            commands::auth_commands::is_initialized_command,
            commands::auth_commands::create_first_admin_command,
            commands::auth_commands::login_command,
            commands::auth_commands::logout_command,
            commands::auth_commands::get_current_session_command,
            commands::user_commands::list_users_command,
            commands::user_commands::get_user_command,
            commands::user_commands::get_default_assistant_permissions_command,
            commands::user_commands::create_user_command,
            commands::user_commands::update_user_profile_command,
            commands::user_commands::set_user_active_command,
            commands::user_commands::reset_user_password_command,
            commands::user_commands::update_user_permissions_command,
            commands::child_commands::create_child,
            commands::child_commands::get_child,
            commands::child_commands::list_children,
            commands::child_commands::update_child,
            commands::child_commands::archive_child,
            commands::child_commands::assign_child_to_class,
            commands::child_commands::remove_child_from_class,
            commands::child_commands::list_children_by_class,
            commands::dashboard_commands::get_dashboard_stats,
            commands::dashboard_overview_commands::get_dashboard_children_command,
            commands::dashboard_overview_commands::get_dashboard_enrollment_trend_command,
            commands::dashboard_overview_commands::get_dashboard_attendance_command,
            commands::dashboard_overview_commands::get_dashboard_groups_command,
            commands::dashboard_overview_commands::get_dashboard_finance_command,
            commands::dashboard_overview_commands::get_dashboard_alerts_command,
            commands::dashboard_overview_commands::get_dashboard_activity_command,
            commands::parent_commands::create_parent_command,
            commands::parent_commands::get_parent_by_id_command,
            commands::parent_commands::list_parents_command,
            commands::parent_commands::update_parent_command,
            commands::parent_commands::delete_parent_command,
            commands::parent_document_commands::create_parent_document_command,
            commands::parent_document_commands::get_parent_documents_command,
            commands::parent_document_commands::get_parent_document_by_id_command,
            commands::parent_document_commands::delete_parent_document_command,
            commands::parent_document_commands::open_parent_document_command,
            commands::child_parent_commands::add_parent_to_child_command,
            commands::child_parent_commands::get_child_parents_command,
            commands::child_parent_commands::get_parent_children_command,
            commands::child_parent_commands::remove_parent_from_child_command,
            commands::employee_commands::create_employee_command,
            commands::employee_commands::get_employee_by_id_command,
            commands::employee_commands::list_employees_command,
            commands::employee_commands::update_employee_command,
            commands::employee_commands::delete_employee_command,
            commands::employee_photo_commands::import_employee_photo_command,
            commands::employee_photo_commands::get_employee_photo_preview_command,
            commands::employee_document_commands::import_employee_identity_document_command,
            commands::employee_document_commands::import_employee_diploma_command,
            commands::employee_document_commands::open_employee_identity_document_command,
            commands::employee_document_commands::open_employee_diploma_command,
            commands::class_commands::create_class_command,
            commands::class_commands::get_class_by_id_command,
            commands::class_commands::list_classes_command,
            commands::class_commands::update_class_command,
            commands::class_commands::delete_class_command,
            commands::subscription_plan_commands::create_subscription_plan_command,
            commands::subscription_plan_commands::get_subscription_plan_by_id_command,
            commands::subscription_plan_commands::list_subscription_plans_command,
            commands::subscription_plan_commands::update_subscription_plan_command,
            commands::subscription_plan_commands::delete_subscription_plan_command,
            commands::child_subscription_commands::assign_subscription_to_child_command,
            commands::child_subscription_commands::list_child_subscriptions_command,
            commands::child_subscription_commands::get_current_child_subscription_command,
            commands::child_subscription_commands::get_child_subscription_by_id_command,
            commands::child_subscription_commands::get_subscription_classification_command,
            commands::child_subscription_commands::list_child_subscriptions_overview_command,
            commands::child_subscription_commands::get_child_subscriptions_overview_statistics_command,
            commands::financial_transaction_commands::register_subscription_payment_command,
            commands::financial_transaction_commands::list_financial_transactions_command,
            commands::financial_transaction_commands::list_financial_categories_command,
            commands::financial_transaction_commands::get_financial_statistics_command,
            commands::attendance_commands::create_attendance_command,
            commands::attendance_commands::update_attendance_command,
            commands::attendance_commands::list_attendance_command,
            commands::attendance_commands::get_child_attendance_history_command,
            commands::attendance_commands::scan_child_barcode_command,
            commands::attendance_report_commands::get_attendance_summary_command,
            commands::attendance_report_commands::list_attendance_report_command,
            commands::attendance_report_commands::get_class_attendance_summary_command,
            commands::attendance_report_commands::get_child_attendance_summary_command,
            commands::attendance_report_commands::get_period_attendance_overview_command,
            commands::subscription_payment_report_commands::get_subscription_report_summary_command,
            commands::subscription_payment_report_commands::list_subscription_report_command,
            commands::subscription_payment_report_commands::get_payment_report_summary_command,
            commands::subscription_payment_report_commands::list_payment_report_command,
            commands::financial_report_commands::get_financial_report_summary_command,
            commands::financial_report_commands::list_financial_report_command,
            commands::financial_report_commands::get_financial_trend_command,
            commands::financial_report_commands::get_revenue_by_payment_method_command,
            commands::financial_report_commands::get_revenue_by_class_command,
            commands::schedule_entry_commands::create_schedule_entry_command,
            commands::schedule_entry_commands::update_schedule_entry_command,
            commands::schedule_entry_commands::delete_schedule_entry_command,
            commands::schedule_entry_commands::list_schedule_entries_command,
            commands::notification_commands::list_notifications_command,
            commands::notification_commands::get_unread_notification_count_command,
            commands::notification_commands::mark_notification_read_command,
            commands::notification_commands::mark_all_notifications_read_command,
            commands::notification_commands::dismiss_notification_command,
            commands::notification_commands::refresh_notifications_command,
            commands::creche_settings_commands::get_creche_settings_command,
            commands::creche_settings_commands::save_creche_settings_command,
            commands::creche_settings_commands::import_creche_logo_command,
            commands::creche_settings_commands::get_creche_logo_preview_command,
            commands::photo_commands::import_child_photo,
            commands::photo_commands::read_image_preview,
            commands::photo_commands::get_child_photo_preview,
            commands::certificate_commands::import_child_medical_certificate,
            commands::certificate_commands::open_child_medical_certificate,
            commands::pdf_commands::open_child_attestation,
            commands::pdf_commands::open_child_card,
            commands::pdf_commands::save_attestation_as,
            commands::pdf_commands::save_child_card_as,
            commands::pdf_commands::save_medical_certificate_as,
            commands::pdf_commands::open_child_subscription_receipt,
            commands::pdf_commands::save_child_subscription_receipt_as,
            commands::backup_commands::get_backup_status_command,
            commands::backup_commands::update_backup_settings_command,
            commands::backup_commands::create_backup_command,
            commands::backup_commands::verify_backup_archive_command,
            commands::backup_commands::stage_restore_command,
            commands::backup_commands::restart_app_command,
            commands::expense_commands::list_expense_categories_command,
            commands::expense_commands::create_expense_category_command,
            commands::expense_commands::update_expense_category_command,
            commands::expense_commands::set_expense_category_active_command,
            commands::expense_commands::create_expense_command,
            commands::expense_commands::update_expense_command,
            commands::expense_commands::get_expense_command,
            commands::expense_commands::list_expenses_command,
            commands::expense_commands::get_expense_summary_command,
            commands::expense_commands::cancel_expense_command,
            commands::expense_commands::get_expense_breakdown_command,
            commands::expense_commands::attach_expense_invoice_command,
            commands::expense_commands::remove_expense_invoice_command,
            commands::expense_commands::open_expense_invoice_command,
            commands::expense_commands::save_expense_invoice_as_command,
            commands::cash_commands::get_current_cash_session_command,
            commands::cash_commands::get_cash_session_command,
            commands::cash_commands::list_cash_sessions_command,
            commands::cash_commands::list_cash_movements_command,
            commands::cash_commands::list_unassigned_cash_transactions_command,
            commands::cash_commands::open_cash_session_command,
            commands::cash_commands::close_cash_session_command,
            commands::cash_commands::create_manual_cash_movement_command,
            commands::cash_commands::cancel_cash_movement_command,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Runs for the lifetime of the application, on its own native OS
/// thread (never the UI thread, never blocking any command): once at
/// startup (catching up on a backup that was due while the
/// application was closed — "do not require the application to
/// remain open continuously"), then every
/// `BACKUP_SCHEDULER_CHECK_INTERVAL` thereafter for as long as the
/// application stays open. Each tick only ever checks whether a full
/// weekly backup is due; a previously-pending USB copy is retried as
/// the *first* step of whichever backup (scheduled or manual) runs
/// next, never independently on its own hourly tick — see
/// `run_backup`'s own doc comment. Guarded by the same
/// `BackupRunningState` flag `create_backup` itself acquires, so this
/// loop can never run concurrently with a manual "Créer une
/// sauvegarde maintenant" click or with itself.
fn run_backup_scheduler_loop(app: tauri::AppHandle) {
    loop {
        let db_state = app.state::<database::DbState>();
        let running_state = app.state::<services::backup_service::BackupRunningState>();

        let is_due = db_state
            .0
            .lock()
            .ok()
            .and_then(|conn| repositories::backup_repository::is_backup_due(&conn, services::backup_service::BACKUP_INTERVAL_DAYS).ok())
            .unwrap_or(false);

        if is_due {
            match commands::child_commands::resolve_app_local_data_dir(&app) {
                Ok(app_local_data_dir) => {
                    if let Err(err) =
                        services::backup_service::create_backup(&db_state, &running_state, &app_local_data_dir, models::backup::BackupRunKind::Scheduled)
                    {
                        eprintln!("[backup] scheduled backup failed: {err}");
                    }
                }
                Err(err) => eprintln!("[backup] could not resolve the application data directory for the scheduled backup: {err}"),
            }
        }

        std::thread::sleep(BACKUP_SCHEDULER_CHECK_INTERVAL);
    }
}
