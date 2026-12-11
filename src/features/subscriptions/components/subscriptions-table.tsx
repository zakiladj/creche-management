import { useState } from "react";
import { Eye, FileText, Loader2 } from "lucide-react";
import { toast } from "sonner";

import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

import { usePermission } from "@/features/auth/hooks/use-permission";

import { RenewSubscriptionDialog } from "./renew-subscription-dialog";
import { SubscriptionStatusBadge, subscriptionOverviewStatus } from "./subscription-status-badge";
import { useChildSubscription } from "../hooks/use-child-subscription";
import { useRowPhotoPreviews } from "../hooks/use-row-photo-previews";
import { openChildSubscriptionReceipt } from "../api/subscriptions-api";
import { SUBSCRIPTION_TYPE_LABELS, formatDateFr } from "../lib/subscription-format";
import type { ChildSubscriptionOverviewRow } from "../types/subscription";

const HEADER_LABELS = [
  "Photo",
  "Nom enfant",
  "Prénom enfant",
  "Classe",
  "Type abonnement",
  "Date début",
  "Date fin",
  "Statut",
  "Actions",
];

/**
 * "Renouveler" row action — only ever mounted for a row already known
 * to need renewal (`subscriptionOverviewStatus(row.end_date) !==
 * "ACTIVE"`), so its own `useChildSubscription` hook call is always
 * unconditional within this component's own lifetime (React's rules of
 * hooks), even though the table only renders it for *some* rows.
 * `RenewSubscriptionDialog` needs the full `ChildSubscription` record
 * (not just this row's own display fields) to seed its defaults —
 * fetched lazily here via the one command added for this phase
 * (`get_child_subscription_by_id_command`), reusing the *existing*,
 * unmodified `RenewSubscriptionDialog` unchanged.
 */
function RenewSubscriptionRowAction({
  row,
  onRenewed,
}: {
  row: ChildSubscriptionOverviewRow;
  onRenewed: () => void;
}) {
  const { childSubscription, loading } = useChildSubscription(row.child_subscription_id);

  if (loading || childSubscription === null) {
    return (
      <Button variant="default" size="sm" disabled aria-label="Chargement du renouvellement">
        <Loader2 className="size-3.5 animate-spin" />
        Renouveler
      </Button>
    );
  }

  return (
    <RenewSubscriptionDialog childId={row.child_id} expiringSubscription={childSubscription} onRenewed={onRenewed} />
  );
}

interface SubscriptionsTableProps {
  data: ChildSubscriptionOverviewRow[];
  onViewDetail: (row: ChildSubscriptionOverviewRow) => void;
  onRenewed: () => void;
}

/**
 * Table for the Subscription Monitoring list (Phase 10.6) — exactly
 * the columns this phase's own spec names. No sortable headers: this
 * list is always ordered soonest-to-expire first by the backend itself
 * (see `child_subscription_repository`'s own doc comment on why there
 * is no sort whitelist here), the same "plain table, no TanStack
 * machinery needed" precedent `ChildSubscriptionSection`'s own
 * "Historique abonnement" table already set for a table with no sort
 * controls.
 */
export function SubscriptionsTable({ data, onViewDetail, onRenewed }: SubscriptionsTableProps) {
  const { manage } = usePermission("SUBSCRIPTIONS");
  const [pendingReceiptId, setPendingReceiptId] = useState<number | null>(null);
  const { photoUrlsByChildId } = useRowPhotoPreviews(data.map((row) => row.child_id));

  async function handlePrintReceipt(row: ChildSubscriptionOverviewRow) {
    if (pendingReceiptId !== null) return; // one receipt action in flight at a time
    setPendingReceiptId(row.child_subscription_id);
    try {
      await openChildSubscriptionReceipt(row.child_subscription_id);
    } catch (err) {
      console.error("[subscriptions] open_child_subscription_receipt failed:", err);
      toast.error("Impossible de générer le reçu.");
    } finally {
      setPendingReceiptId(null);
    }
  }

  return (
    <div className="overflow-auto rounded-md border border-border">
      <Table>
        <TableHeader>
          <TableRow>
            {HEADER_LABELS.map((label) => (
              <TableHead key={label}>{label}</TableHead>
            ))}
          </TableRow>
        </TableHeader>
        <TableBody>
          {data.map((row) => {
            const needsRenewal = subscriptionOverviewStatus(row.end_date) !== "ACTIVE";
            const photoUrl = photoUrlsByChildId.get(row.child_id) ?? null;
            const isPrinting = pendingReceiptId === row.child_subscription_id;

            return (
              <TableRow key={row.child_subscription_id}>
                <TableCell>
                  <Avatar>
                    {photoUrl ? <AvatarImage src={photoUrl} alt="" /> : null}
                    <AvatarFallback>
                      {row.child_first_name.charAt(0)}
                      {row.child_last_name.charAt(0)}
                    </AvatarFallback>
                  </Avatar>
                </TableCell>
                <TableCell className="font-medium text-foreground">{row.child_last_name}</TableCell>
                <TableCell>{row.child_first_name}</TableCell>
                <TableCell>{row.class_name ?? "—"}</TableCell>
                <TableCell>{SUBSCRIPTION_TYPE_LABELS[row.subscription_type]}</TableCell>
                <TableCell>{formatDateFr(row.start_date)}</TableCell>
                <TableCell>{formatDateFr(row.end_date)}</TableCell>
                <TableCell>
                  <SubscriptionStatusBadge endDate={row.end_date} />
                </TableCell>
                <TableCell>
                  <div className="flex flex-wrap items-center gap-1.5 whitespace-nowrap">
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={() => onViewDetail(row)}
                      aria-label={`Voir le détail de l'abonnement de ${row.child_first_name} ${row.child_last_name}`}
                    >
                      <Eye className="size-3.5" />
                      Voir détail
                    </Button>
                    <Button
                      variant="outline"
                      size="sm"
                      disabled={pendingReceiptId !== null}
                      onClick={() => void handlePrintReceipt(row)}
                      aria-label="Imprimer le reçu de paiement"
                    >
                      {isPrinting ? <Loader2 className="size-3.5 animate-spin" /> : <FileText className="size-3.5" />}
                      Imprimer reçu
                    </Button>
                    {needsRenewal && manage ? <RenewSubscriptionRowAction row={row} onRenewed={onRenewed} /> : null}
                  </div>
                </TableCell>
              </TableRow>
            );
          })}
        </TableBody>
      </Table>
    </div>
  );
}

export function SubscriptionsTableSkeleton({ rows = 8 }: { rows?: number }) {
  return (
    <Table>
      <TableHeader>
        <TableRow>
          {HEADER_LABELS.map((label) => (
            <TableHead key={label}>{label}</TableHead>
          ))}
        </TableRow>
      </TableHeader>
      <TableBody>
        {Array.from({ length: rows }, (_, rowIndex) => (
          <TableRow key={rowIndex}>
            {HEADER_LABELS.map((label) => (
              <TableCell key={label}>
                <Skeleton className="h-4 w-full max-w-24" />
              </TableCell>
            ))}
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
