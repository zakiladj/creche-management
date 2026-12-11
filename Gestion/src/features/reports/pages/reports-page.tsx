import { useState } from "react";
import { CalendarRange, CreditCard, PiggyBank, Repeat, School, UserRound, CalendarDays, CalendarCheck } from "lucide-react";

import { PageHeader } from "@/components/page-header";
import { Button } from "@/components/ui/button";
import { usePermission } from "@/features/auth/hooks/use-permission";

import { ClassReportView } from "../components/class-report-view";
import { ChildReportView } from "../components/child-report-view";
import { DailyReportView } from "../components/daily-report-view";
import { FinancialReportView } from "../components/financial-report-view";
import { PaymentReportView } from "../components/payment-report-view";
import { PeriodReportView } from "../components/period-report-view";
import { SubscriptionReportView } from "../components/subscription-report-view";

type ReportSection = "attendance" | "subscriptions" | "payments" | "finances";
type AttendanceView = "daily" | "class" | "child" | "period";

/**
 * Reports page at `/reports` — the single "Rapports" destination for
 * every read-only report in this project. Four top-level sections
 * (Présence / Abonnements / Paiements / Finances), matching the
 * information architecture:
 *
 * ```
 * Rapports
 * ├── Présence
 * ├── Abonnements
 * ├── Paiements
 * └── Finances
 * ```
 *
 * **Présence** (Phase 12.1) is unchanged from its own original
 * shipped shape — the exact same 4-view toggle
 * (Daily/Class/Child/Period) and the exact same components, just
 * nested one level deeper under this new outer section switch; no
 * Attendance Reports component was modified to make room for Phase
 * 12.2 or 12.3. **Abonnements** and **Paiements** (Phase 12.2) are
 * untouched by this phase too. **Finances** (Phase 12.3) is the new
 * section added alongside them, reusing the same page-level pattern (a
 * button-row mode toggle, not separate routes) `AttendancePage`'s own
 * Manual/Scanner toggle and this page's own Présence toggle already
 * established. Nothing on this page can create, update, or delete an
 * attendance record, subscription, payment, or financial transaction —
 * see each view's own component for its own read-only guarantee.
 */
/**
 * "Reports Security" rule (Phase 16.1): `REPORTS` `VIEW` alone (already
 * required just to reach this page via `RouteGuard`) never exposes a
 * report's own source domain — each of the 4 sections additionally
 * needs the matching domain's own `VIEW`, exactly mirroring what each
 * section's own backend commands independently require
 * (`attendance_report_commands.rs`/`subscription_payment_report_commands.rs`/
 * `financial_report_commands.rs`). A section the Assistant lacks is not
 * merely disabled — its tab is not rendered at all.
 */
export function ReportsPage() {
  const { view: canViewAttendance } = usePermission("ATTENDANCE");
  const { view: canViewSubscriptions } = usePermission("SUBSCRIPTIONS");
  const { view: canViewFinance } = usePermission("FINANCE");

  const availableSections = [
    canViewAttendance && "attendance",
    canViewSubscriptions && "subscriptions",
    canViewFinance && "payments",
    canViewFinance && "finances",
  ].filter((value): value is ReportSection => value !== false);

  const [section, setSection] = useState<ReportSection>(availableSections[0] ?? "attendance");
  const [attendanceView, setAttendanceView] = useState<AttendanceView>("daily");

  if (availableSections.length === 0) {
    return (
      <div>
        <PageHeader title="Rapports" subtitle="Consultez des rapports de présence, d'abonnements, de paiements et de finances basés sur les données existantes." />
        <p className="text-sm text-muted-foreground">Votre compte n'a accès à aucune section de rapports pour le moment.</p>
      </div>
    );
  }

  return (
    <div>
      <PageHeader title="Rapports" subtitle="Consultez des rapports de présence, d'abonnements, de paiements et de finances basés sur les données existantes." />

      <div className="mb-5 flex flex-wrap items-center gap-2">
        {canViewAttendance && (
          <Button variant={section === "attendance" ? "default" : "outline"} onClick={() => setSection("attendance")}>
            <CalendarCheck className="size-3.5" />
            Présence
          </Button>
        )}
        {canViewSubscriptions && (
          <Button variant={section === "subscriptions" ? "default" : "outline"} onClick={() => setSection("subscriptions")}>
            <Repeat className="size-3.5" />
            Abonnements
          </Button>
        )}
        {canViewFinance && (
          <Button variant={section === "payments" ? "default" : "outline"} onClick={() => setSection("payments")}>
            <CreditCard className="size-3.5" />
            Paiements
          </Button>
        )}
        {canViewFinance && (
          <Button variant={section === "finances" ? "default" : "outline"} onClick={() => setSection("finances")}>
            <PiggyBank className="size-3.5" />
            Finances
          </Button>
        )}
      </div>

      {section === "attendance" ? (
        <>
          <div className="mb-5 flex flex-wrap items-center gap-2">
            <Button variant={attendanceView === "daily" ? "default" : "outline"} onClick={() => setAttendanceView("daily")}>
              <CalendarDays className="size-3.5" />
              Rapport journalier
            </Button>
            <Button variant={attendanceView === "class" ? "default" : "outline"} onClick={() => setAttendanceView("class")}>
              <School className="size-3.5" />
              Par classe
            </Button>
            <Button variant={attendanceView === "child" ? "default" : "outline"} onClick={() => setAttendanceView("child")}>
              <UserRound className="size-3.5" />
              Par enfant
            </Button>
            <Button variant={attendanceView === "period" ? "default" : "outline"} onClick={() => setAttendanceView("period")}>
              <CalendarRange className="size-3.5" />
              Période / Mensuel
            </Button>
          </div>

          {attendanceView === "daily" ? <DailyReportView /> : null}
          {attendanceView === "class" ? <ClassReportView /> : null}
          {attendanceView === "child" ? <ChildReportView /> : null}
          {attendanceView === "period" ? <PeriodReportView /> : null}
        </>
      ) : null}

      {section === "subscriptions" ? <SubscriptionReportView /> : null}
      {section === "payments" ? <PaymentReportView /> : null}
      {section === "finances" ? <FinancialReportView /> : null}
    </div>
  );
}
