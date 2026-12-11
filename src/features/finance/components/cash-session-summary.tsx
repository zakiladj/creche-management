import { Badge } from "@/components/ui/badge";

import { CASH_SESSION_STATUS_LABELS, describeDifference, formatDateTimeFr, formatSignedPriceFr } from "../lib/cash-format";
import { formatPriceFr } from "../lib/finance-format";
import type { CashSession } from "../types/cash";

function Field({ label, value, emphasis }: { label: string; value: React.ReactNode; emphasis?: boolean }) {
  return (
    <div className="flex flex-col gap-0.5">
      <span className="text-xs font-medium text-muted-foreground">{label}</span>
      <span className={emphasis ? "text-base font-semibold text-foreground" : "text-sm text-foreground"}>{value}</span>
    </div>
  );
}

/**
 * Read-only summary of one cash session — open (live theoretical
 * balance) or closed (the stored closing snapshot). Nothing here is
 * editable: closing figures are never inputs. Cash balance is shown
 * separately from, and never mixed into, Revenus / Charges / Résultat net.
 */
export function CashSessionSummary({ session }: { session: CashSession }) {
  const closed = session.status === "CLOSED";
  return (
    <div className="flex flex-col gap-4">
      <div className="flex items-center gap-2">
        <span className="text-sm font-medium text-foreground">Caisse n°{session.id}</span>
        <Badge variant={closed ? "secondary" : "success"}>{CASH_SESSION_STATUS_LABELS[session.status]}</Badge>
      </div>

      <div className="grid grid-cols-2 gap-x-4 gap-y-3 sm:grid-cols-3 lg:grid-cols-4">
        <Field label="Fond de caisse" value={formatPriceFr(session.opening_amount)} />
        <Field label="Entrées espèces" value={formatPriceFr(session.cash_in_total)} />
        <Field label="Sorties espèces" value={formatPriceFr(session.cash_out_total)} />
        <Field label="Solde théorique" value={formatPriceFr(session.theoretical_balance)} emphasis />

        <Field label="Paiements espèces" value={formatPriceFr(session.payments_in_total)} />
        <Field label="Charges espèces" value={formatPriceFr(session.expenses_out_total)} />
        <Field label="Mouvements manuels entrants" value={formatPriceFr(session.manual_in_total)} />
        <Field label="Mouvements manuels sortants" value={formatPriceFr(session.manual_out_total)} />

        <Field label="Ouverte le" value={formatDateTimeFr(session.opened_at)} />
        <Field label="Ouverte par" value={session.opened_by_name} />
        {closed && session.closed_at ? (
          <>
            <Field label="Fermée le" value={formatDateTimeFr(session.closed_at)} />
            <Field label="Fermée par" value={session.closed_by_name ?? "—"} />
            <Field label="Solde réel" value={session.counted_amount !== null ? formatPriceFr(session.counted_amount) : "—"} emphasis />
            <Field
              label="Écart"
              value={
                session.difference_amount !== null ? (
                  <span className={session.difference_amount === 0 ? "text-success" : "text-destructive"}>
                    {formatSignedPriceFr(session.difference_amount)} — {describeDifference(session.difference_amount)}
                  </span>
                ) : (
                  "—"
                )
              }
              emphasis
            />
          </>
        ) : null}
      </div>

      {session.opening_notes ? <p className="text-xs text-muted-foreground">Observation à l'ouverture : {session.opening_notes}</p> : null}
      {session.closing_notes ? <p className="text-xs text-muted-foreground">Observation à la clôture : {session.closing_notes}</p> : null}
    </div>
  );
}
