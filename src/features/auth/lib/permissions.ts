import type { AuthenticatedUser, Module, ModulePermission } from "../types/auth";

/** French labels for every customizable module — used by the navigation, route guards, and the User Management permission matrix. */
export const MODULE_LABELS: Record<Module, string> = {
  CHILDREN: "Enfants",
  PARENTS: "Parents",
  EMPLOYEES: "Employés",
  CLASSES: "Classes",
  SUBSCRIPTIONS: "Abonnements",
  ATTENDANCE: "Présences",
  FINANCE: "Finance",
  REPORTS: "Rapports",
  PLANNING: "Planning",
  NOTIFICATIONS: "Notifications",
  SETTINGS: "Paramètres",
};

/** Stable render order for the permission matrix — mirrors `Module::ALL` in `src-tauri/src/models/permission.rs`. */
export const ALL_MODULES: Module[] = [
  "CHILDREN",
  "PARENTS",
  "EMPLOYEES",
  "CLASSES",
  "SUBSCRIPTIONS",
  "ATTENDANCE",
  "FINANCE",
  "REPORTS",
  "PLANNING",
  "NOTIFICATIONS",
  "SETTINGS",
];

function findPermission(user: AuthenticatedUser | null, module: Module): ModulePermission | undefined {
  return user?.permissions.find((permission) => permission.module === module);
}

/**
 * `true` if `user` can view `module` — an `ADMIN` always can
 * (rule: "ADMIN permissions must NOT depend on a permission matrix").
 * This mirrors the backend's own `auth::require_view` exactly, but
 * this frontend check is UX only (hiding a menu item, a route); the
 * backend re-checks independently on every command, since hiding UI
 * is never itself the security boundary.
 */
export function canView(user: AuthenticatedUser | null, module: Module): boolean {
  if (!user) return false;
  if (user.role === "ADMIN") return true;
  return findPermission(user, module)?.can_view ?? false;
}

/** Same as `canView`, for `can_manage` — mirrors `auth::require_manage`. */
export function canManage(user: AuthenticatedUser | null, module: Module): boolean {
  if (!user) return false;
  if (user.role === "ADMIN") return true;
  return findPermission(user, module)?.can_manage ?? false;
}

/**
 * Enforces "MANAGE implies VIEW" in the permission-matrix editor's own
 * UX (rule: "never rely on frontend validation alone" — the backend
 * re-enforces this independently in `user_service::normalize_permissions`,
 * this is only the live-editing experience). Toggling MANAGE on forces
 * VIEW on; toggling VIEW off forces MANAGE off.
 */
export function toggleModulePermission(permissions: ModulePermission[], module: Module, field: "can_view" | "can_manage", value: boolean): ModulePermission[] {
  return permissions.map((permission) => {
    if (permission.module !== module) return permission;
    if (field === "can_manage") {
      return { ...permission, can_manage: value, can_view: value ? true : permission.can_view };
    }
    return { ...permission, can_view: value, can_manage: value ? permission.can_manage : false };
  });
}
