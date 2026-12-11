import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { MemoryRouter } from "react-router";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { AuthenticatedUser } from "@/features/auth/types/auth";
import type {
  DashboardAlerts,
  DashboardAttendance,
  DashboardChildren,
  DashboardGroups,
  EnrollmentTrend,
} from "@/features/dashboard/types/dashboard-overview";
import { DashboardPage } from "./dashboard-page";

vi.mock("@/features/dashboard/api/dashboard-overview-api");
vi.mock("@/features/auth/context/auth-context", () => ({ useAuth: () => ({ user: currentUser }) }));

import * as api from "@/features/dashboard/api/dashboard-overview-api";

let currentUser: AuthenticatedUser;

const assistant = (modules: string[]): AuthenticatedUser => ({
  id: 2,
  full_name: "Assistante",
  username: "assist",
  role: "ASSISTANT",
  permissions: modules.map((module) => ({ module: module as never, can_view: true, can_manage: false })),
});
const admin: AuthenticatedUser = { id: 1, full_name: "Admin", username: "admin", role: "ADMIN", permissions: [] };

const children: DashboardChildren = {
  active_children: 12,
  total_children: 15,
  new_this_month: 3,
  new_previous_month: 1,
  unassigned_active_children: 0,
  recent_registrations: [{ child_id: 7, first_name: "Lina", last_name: "Haddad", enrollment_date: "2026-03-02", registration_number: "CRE-2026-0007", group_name: "Les Papillons" }],
  upcoming_birthdays: [],
};
const trend: EnrollmentTrend = { months: 6, points: [{ month: "2026-03", new_registrations: 3, is_current_month: true }] };
const attendance: DashboardAttendance = {
  date: "2026-03-11",
  expected_children: 12,
  present: 8,
  late: 1,
  absent: 2,
  excused: 0,
  recorded: 10,
  not_recorded: 2,
  week: [],
};
const groups: DashboardGroups = {
  groups: [{ group_id: 1, name: "Les Papillons", children_count: 8, capacity: 10, available_places: 2 }],
  active_children: 12,
  unassigned_active_children: 4,
  total_capacity: 10,
  occupied_places: 8,
  occupancy_percent: 80,
  full_groups: 0,
};
const noAlerts: DashboardAlerts = { items: [] };

function mockAll() {
  vi.mocked(api.getDashboardChildren).mockResolvedValue(children);
  vi.mocked(api.getDashboardEnrollmentTrend).mockResolvedValue(trend);
  vi.mocked(api.getDashboardAttendance).mockResolvedValue(attendance);
  vi.mocked(api.getDashboardGroups).mockResolvedValue(groups);
  vi.mocked(api.getDashboardFinance).mockResolvedValue({
    period_start: "2026-03-01",
    period_end: "2026-03-31",
    collected: 1000,
    expenses: 400,
    net_result: 600,
    open_cash_session: null,
    pending_payments_count: 2,
    pending_payments_amount: 300,
  });
  vi.mocked(api.getDashboardAlerts).mockResolvedValue(noAlerts);
  vi.mocked(api.getDashboardActivity).mockResolvedValue({ items: [] });
}

function renderPage() {
  return render(
    <MemoryRouter>
      <DashboardPage />
    </MemoryRouter>,
  );
}

describe("DashboardPage", () => {
  // `globals: false` in vitest.config.ts, so RTL does not auto-clean.
  afterEach(cleanup);

  beforeEach(() => {
    vi.resetAllMocks();
    currentUser = admin;
    mockAll();
  });

  it("renders real values, real group names and the honest empty-alert state", async () => {
    renderPage();
    expect(await screen.findByText("Tableau de bord")).toBeInTheDocument();
    expect(await screen.findByLabelText("Enfants inscrits : 12")).toBeInTheDocument();
    expect(await screen.findByText("8 / 12")).toBeInTheDocument(); // Présents / attendus
    expect(await screen.findByText("80 %")).toBeInTheDocument();
    expect((await screen.findAllByText("Les Papillons")).length).toBeGreaterThan(0);
    expect(await screen.findByText("Aucune alerte")).toBeInTheDocument();
    expect(screen.queryByText("Salle des petits")).not.toBeInTheDocument();
  });

  it("never calls a module's endpoint the user cannot view, and shows it as restricted", async () => {
    currentUser = assistant(["CHILDREN"]);
    renderPage();
    await waitFor(() => expect(api.getDashboardChildren).toHaveBeenCalled());
    expect(api.getDashboardAttendance).not.toHaveBeenCalled();
    expect(api.getDashboardFinance).not.toHaveBeenCalled();
    expect(api.getDashboardGroups).not.toHaveBeenCalled();
    expect(api.getDashboardActivity).not.toHaveBeenCalled();
    expect((await screen.findAllByText("Accès restreint")).length).toBeGreaterThanOrEqual(3);
    expect(await screen.findByText("Lina Haddad")).toBeInTheDocument();
  });

  it("keeps the other widgets alive when one fails", async () => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    vi.mocked(api.getDashboardFinance).mockRejectedValue({ kind: "Database", message: "boom" });
    renderPage();
    expect(await screen.findByText("Données indisponibles")).toBeInTheDocument();
    expect(await screen.findByText("8 / 12")).toBeInTheDocument();
    expect(screen.queryByText("boom")).not.toBeInTheDocument();
  });

  it("shows a backend Forbidden as restricted, not as a failure", async () => {
    vi.mocked(api.getDashboardAttendance).mockRejectedValue({ kind: "Forbidden", message: "forbidden" });
    renderPage();
    expect(await screen.findByText("Votre compte n'a pas accès au module Présences.")).toBeInTheDocument();
    expect(screen.queryByText("Données indisponibles")).not.toBeInTheDocument();
  });

  it("does not poll: each endpoint is called once on open", async () => {
    renderPage();
    await screen.findByText("Aucune alerte");
    expect(api.getDashboardChildren).toHaveBeenCalledTimes(1);
    expect(api.getDashboardAlerts).toHaveBeenCalledTimes(1);
  });
});
