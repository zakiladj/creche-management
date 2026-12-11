import { lazy, Suspense, type ReactNode } from "react";
import { BrowserRouter, Route, Routes } from "react-router";

import { ThemeProvider } from "@/components/theme-provider";
import { TooltipProvider } from "@/components/ui/tooltip";
import { Toaster } from "@/components/ui/sonner";
import { AppShell } from "@/components/layout/app-shell";
import { RouteErrorBoundary } from "@/components/route-error-boundary";
import { RouteLoadingFallback } from "@/components/route-loading-fallback";
import { DashboardPage } from "@/pages/dashboard-page";
import { PlaceholderPage } from "@/pages/placeholder-page";
import { AuthProvider, useAuth } from "@/features/auth/context/auth-context";
import { RequireAdmin, RouteGuard } from "@/features/auth/components/route-guard";
import { LoginPage } from "@/features/auth/pages/login-page";
import { FirstAdminSetupPage } from "@/features/auth/pages/first-admin-setup-page";
import { ChildrenPage } from "@/features/children/pages/children-page";
import { NewChildPage } from "@/features/children/pages/new-child-page";
import { ChildDetailPage } from "@/features/children/pages/child-detail-page";
import { EditChildPage } from "@/features/children/pages/edit-child-page";
import { ParentsPage } from "@/features/parents/pages/parents-page";
import { NewParentPage } from "@/features/parents/pages/new-parent-page";
import { ParentDetailPage } from "@/features/parents/pages/parent-detail-page";
import { EditParentPage } from "@/features/parents/pages/edit-parent-page";
import { EmployeesPage } from "@/features/employees/pages/employees-page";
import { NewEmployeePage } from "@/features/employees/pages/new-employee-page";
import { EmployeeDetailPage } from "@/features/employees/pages/employee-detail-page";
import { EditEmployeePage } from "@/features/employees/pages/edit-employee-page";
import { ClassesPage } from "@/features/classes/pages/classes-page";
import { NewClassPage } from "@/features/classes/pages/new-class-page";
import { ClassDetailPage } from "@/features/classes/pages/class-detail-page";
import { EditClassPage } from "@/features/classes/pages/edit-class-page";
import { SubscriptionsPage } from "@/features/subscriptions/pages/subscriptions-page";
import { SubscriptionPlansPage } from "@/features/subscriptions/pages/subscription-plans-page";
import { NewSubscriptionPlanPage } from "@/features/subscriptions/pages/new-subscription-plan-page";
import { SubscriptionPlanDetailPage } from "@/features/subscriptions/pages/subscription-plan-detail-page";
import { EditSubscriptionPlanPage } from "@/features/subscriptions/pages/edit-subscription-plan-page";
import { CrecheSettingsPage } from "@/features/settings/pages/creche-settings-page";
import { AttendancePage } from "@/features/attendance/pages/attendance-page";
import { AttendanceHistoryPage } from "@/features/attendance/pages/attendance-history-page";
import { UsersPage } from "@/features/users/pages/users-page";
import { AuditLogPage } from "@/features/audit/pages/audit-log-page";
import { navItems } from "@/config/navigation";

/**
 * Route-level code splitting (Phase 15.1) — these four pages are each
 * a single, self-contained route (no New/Edit/Detail siblings to
 * fragment) and are either heavy (Reports pulls in `chart.js`/
 * `react-chartjs-2`, by far the largest dependency in this project)
 * or genuinely less frequently opened than the core daily-use
 * Children/Parents/Employees/Classes/Subscriptions/Attendance
 * workflow — the "smallest useful set" this phase's own instruction
 * asked for, not a blanket split of every route. Every other page
 * stays a plain static import, including Attendance's own two routes
 * (core, frequently used), the small `CrecheSettingsPage`, and the
 * new, infrequently-opened, Admin-only `UsersPage` (Phase 16.1) — kept
 * static rather than expanding this phase's own lazy-loading scope,
 * which this (unrelated) phase's brief explicitly asked not to touch.
 */
const ReportsPage = lazy(() => import("@/features/reports/pages/reports-page").then((module) => ({ default: module.ReportsPage })));
const PlanningPage = lazy(() => import("@/features/scheduling/pages/planning-page").then((module) => ({ default: module.PlanningPage })));
const NotificationsPage = lazy(() => import("@/features/notifications/pages/notifications-page").then((module) => ({ default: module.NotificationsPage })));
const FinancialTransactionsPage = lazy(() => import("@/features/finance/pages/financial-transactions-page").then((module) => ({ default: module.FinancialTransactionsPage })));
const ExpensesPage = lazy(() => import("@/features/finance/pages/expenses-page").then((module) => ({ default: module.ExpensesPage })));
const CashPage = lazy(() => import("@/features/finance/pages/cash-page").then((module) => ({ default: module.CashPage })));

/** `<Route element={...}>` cannot itself be wrapped in `<Suspense>`/an error boundary (React Router's `<Routes>` only recognizes direct `<Route>` children) — this wraps each lazy route's own `element` instead, once per route, rather than repeating the same three-level JSX at every call site. */
function LazyRoute({ children }: { children: ReactNode }) {
  return (
    <RouteErrorBoundary>
      <Suspense fallback={<RouteLoadingFallback />}>{children}</Suspense>
    </RouteErrorBoundary>
  );
}

/**
 * Three-state bootstrap gate (Phase 16.1), decided by `AuthProvider`
 * from the backend alone, never assumed client-side: a brief loading
 * state while the very first `is_initialized_command`/
 * `get_current_session_command` round trip is in flight, First Admin
 * Setup on a fresh install (zero users), Login when initialized but
 * nobody is currently logged in, otherwise the normal application
 * shell/router. This is "Route Protection" layer #2 in spirit — the
 * router below never even mounts for an unauthenticated visitor.
 */
function AppContent() {
  const { status, user } = useAuth();

  if (status === "loading") {
    return <div className="flex h-screen w-screen items-center justify-center bg-background" />;
  }

  if (status === "setup") {
    return <FirstAdminSetupPage />;
  }

  if (!user) {
    return <LoginPage />;
  }

  return (
    <BrowserRouter>
      <Routes>
        <Route element={<AppShell />}>
          <Route index element={<DashboardPage />} />
          <Route path="/children" element={<RouteGuard module="CHILDREN"><ChildrenPage /></RouteGuard>} />
          <Route path="/children/new" element={<RouteGuard module="CHILDREN"><NewChildPage /></RouteGuard>} />
          <Route path="/children/:id" element={<RouteGuard module="CHILDREN"><ChildDetailPage /></RouteGuard>} />
          <Route path="/children/:id/edit" element={<RouteGuard module="CHILDREN"><EditChildPage /></RouteGuard>} />
          <Route path="/parents" element={<RouteGuard module="PARENTS"><ParentsPage /></RouteGuard>} />
          <Route path="/parents/new" element={<RouteGuard module="PARENTS"><NewParentPage /></RouteGuard>} />
          <Route path="/parents/:id" element={<RouteGuard module="PARENTS"><ParentDetailPage /></RouteGuard>} />
          <Route path="/parents/:id/edit" element={<RouteGuard module="PARENTS"><EditParentPage /></RouteGuard>} />
          <Route path="/employees" element={<RouteGuard module="EMPLOYEES"><EmployeesPage /></RouteGuard>} />
          <Route path="/employees/new" element={<RouteGuard module="EMPLOYEES"><NewEmployeePage /></RouteGuard>} />
          <Route path="/employees/:id" element={<RouteGuard module="EMPLOYEES"><EmployeeDetailPage /></RouteGuard>} />
          <Route path="/employees/:id/edit" element={<RouteGuard module="EMPLOYEES"><EditEmployeePage /></RouteGuard>} />
          <Route path="/groups" element={<RouteGuard module="CLASSES"><ClassesPage /></RouteGuard>} />
          <Route path="/groups/new" element={<RouteGuard module="CLASSES"><NewClassPage /></RouteGuard>} />
          <Route path="/groups/:id" element={<RouteGuard module="CLASSES"><ClassDetailPage /></RouteGuard>} />
          <Route path="/groups/:id/edit" element={<RouteGuard module="CLASSES"><EditClassPage /></RouteGuard>} />
          <Route path="/subscriptions" element={<RouteGuard module="SUBSCRIPTIONS"><SubscriptionsPage /></RouteGuard>} />
          <Route path="/subscriptions/plans" element={<RouteGuard module="SUBSCRIPTIONS"><SubscriptionPlansPage /></RouteGuard>} />
          <Route path="/subscriptions/plans/new" element={<RouteGuard module="SUBSCRIPTIONS"><NewSubscriptionPlanPage /></RouteGuard>} />
          <Route path="/subscriptions/plans/:id" element={<RouteGuard module="SUBSCRIPTIONS"><SubscriptionPlanDetailPage /></RouteGuard>} />
          <Route path="/subscriptions/plans/:id/edit" element={<RouteGuard module="SUBSCRIPTIONS"><EditSubscriptionPlanPage /></RouteGuard>} />
          <Route path="/settings/creche" element={<RouteGuard module="SETTINGS"><CrecheSettingsPage /></RouteGuard>} />
          <Route path="/finance/transactions" element={<RouteGuard module="FINANCE"><LazyRoute><FinancialTransactionsPage /></LazyRoute></RouteGuard>} />
          <Route path="/finance/expenses" element={<RouteGuard module="FINANCE"><LazyRoute><ExpensesPage /></LazyRoute></RouteGuard>} />
          <Route path="/finance/cash" element={<RouteGuard module="FINANCE"><LazyRoute><CashPage /></LazyRoute></RouteGuard>} />
          <Route path="/attendance" element={<RouteGuard module="ATTENDANCE"><AttendancePage /></RouteGuard>} />
          <Route path="/attendance/history" element={<RouteGuard module="ATTENDANCE"><AttendanceHistoryPage /></RouteGuard>} />
          <Route path="/reports" element={<RouteGuard module="REPORTS"><LazyRoute><ReportsPage /></LazyRoute></RouteGuard>} />
          <Route path="/planning" element={<RouteGuard module="PLANNING"><LazyRoute><PlanningPage /></LazyRoute></RouteGuard>} />
          <Route path="/notifications" element={<RouteGuard module="NOTIFICATIONS"><LazyRoute><NotificationsPage /></LazyRoute></RouteGuard>} />
          <Route path="/users" element={<RequireAdmin><UsersPage /></RequireAdmin>} />
          <Route path="/activity-history" element={<RequireAdmin><AuditLogPage /></RequireAdmin>} />
          {navItems
            .filter(
              (item) =>
                item.to !== "/" &&
                item.to !== "/children" &&
                item.to !== "/parents" &&
                item.to !== "/employees" &&
                item.to !== "/groups" &&
                item.to !== "/subscriptions" &&
                item.to !== "/settings/creche" &&
                item.to !== "/finance/transactions" &&
                item.to !== "/finance/expenses" &&
                item.to !== "/finance/cash" &&
                item.to !== "/attendance" &&
                item.to !== "/reports" &&
                item.to !== "/planning" &&
                item.to !== "/notifications" &&
                item.to !== "/users" &&
                item.to !== "/activity-history",
            )
            .map((item) => (
              <Route
                key={item.to}
                path={item.to}
                element={<PlaceholderPage title={item.label} />}
              />
            ))}
        </Route>
      </Routes>
    </BrowserRouter>
  );
}

function App() {
  return (
    <ThemeProvider>
      <TooltipProvider>
        <Toaster position="top-right" />
        <AuthProvider>
          <AppContent />
        </AuthProvider>
      </TooltipProvider>
    </ThemeProvider>
  );
}

export default App;
