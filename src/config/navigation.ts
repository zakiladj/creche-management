import {
  Baby,
  BarChart3,
  Bell,
  CalendarCheck,
  CalendarRange,
  ClipboardList,
  CreditCard,
  DatabaseBackup,
  FileText,
  History,
  LayoutDashboard,
  Receipt,
  Landmark,
  Repeat,
  School,
  Settings,
  Users,
  UserCog,
  UserRoundCog,
  type LucideIcon,
} from "lucide-react";

import type { Module } from "@/features/auth/types/auth";

export interface NavItem {
  to: string;
  label: string;
  icon: LucideIcon;
  /**
   * The module this route's visibility is gated on (Phase 16.1) —
   * `undefined` means "always visible to any authenticated user"
   * (the Dashboard, and the 3 not-yet-built placeholder modules below,
   * which have no backend permission to gate on yet). `AppSidebar`
   * filters by `canView(user, item.module)`; `adminOnly` routes
   * (Users) are never gated by a module at all — only `role === "ADMIN"`.
   */
  module?: Module;
  adminOnly?: boolean;
}

export const navItems: NavItem[] = [
  { to: "/", label: "Tableau de bord", icon: LayoutDashboard },
  { to: "/children", label: "Enfants", icon: Baby, module: "CHILDREN" },
  { to: "/parents", label: "Parents", icon: Users, module: "PARENTS" },
  { to: "/enrollments", label: "Inscriptions", icon: ClipboardList },
  { to: "/groups", label: "Groupes", icon: School, module: "CLASSES" },
  { to: "/subscriptions", label: "Abonnements", icon: Repeat, module: "SUBSCRIPTIONS" },
  { to: "/attendance", label: "Présences", icon: CalendarCheck, module: "ATTENDANCE" },
  { to: "/planning", label: "Planning", icon: CalendarRange, module: "PLANNING" },
  { to: "/reports", label: "Rapports", icon: BarChart3, module: "REPORTS" },
  { to: "/notifications", label: "Notifications", icon: Bell, module: "NOTIFICATIONS" },
  { to: "/finance/transactions", label: "Paiements", icon: CreditCard, module: "FINANCE" },
  { to: "/finance/expenses", label: "Charges", icon: Receipt, module: "FINANCE" },
  { to: "/finance/cash", label: "Caisse", icon: Landmark, module: "FINANCE" },
  { to: "/employees", label: "Employés", icon: UserRoundCog, module: "EMPLOYEES" },
  { to: "/documents", label: "Documents", icon: FileText },
  // Phase 17 follow-up: "Sauvegardes" points directly at the existing
  // "Sauvegarde et restauration" section of the Settings page (added
  // there by Phase 17 itself) — never a separate page, and never a
  // second copy of the Backup & Restore interface. `module:
  // "SETTINGS"` matches the "Paramètres" entry's own gating below,
  // since this is now a second entry point into that exact same
  // guarded route (`RouteGuard module="SETTINGS"` already protects
  // `/settings/creche` itself; this only keeps the *sidebar link's
  // own visibility* consistent with that, it changes no backend
  // authorization at all).
  { to: "/settings/creche", label: "Sauvegardes", icon: DatabaseBackup, module: "SETTINGS" },
  { to: "/settings/creche", label: "Paramètres", icon: Settings, module: "SETTINGS" },
  { to: "/users", label: "Utilisateurs", icon: UserCog, adminOnly: true },
  { to: "/activity-history", label: "Historique des activités", icon: History, adminOnly: true },
];
