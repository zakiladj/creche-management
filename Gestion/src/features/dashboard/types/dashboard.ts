/** Mirrors the Rust `DashboardStats` struct returned by `get_dashboard_stats`. */
export interface DashboardStats {
  total_children: number;
  active_children: number;
  new_registrations: number;
}

/** Same `{ kind, message }` shape every Tauri command rejects with. */
export interface DashboardApiError {
  kind: "Validation" | "NotFound" | "Database";
  message: string;
}
