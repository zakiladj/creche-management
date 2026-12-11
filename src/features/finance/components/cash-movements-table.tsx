import { Ban } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

import { CASH_MOVEMENT_TYPE_LABELS, formatDateTimeFr } from "../lib/cash-format";
import { formatPriceFr } from "../lib/finance-format";
import type { CashMovement } from "../types/cash";

const HEADER_LABELS = ["Date / heure", "Type", "Référence", "Description", "Entrée", "Sortie", "Utilisateur", "Statut", "Actions"];

const MANUAL_TYPES = new Set(["MANUAL_CASH_IN", "MANUAL_CASH_OUT", "DEPOSIT", "WITHDRAWAL", "ADJUSTMENT_IN", "ADJUSTMENT_OUT"]);

interface CashMovementsTableProps {
  data: CashMovement[];
  /** `true` only for an OPEN session and a user with FINANCE manage rights. */
  canCancel: boolean;
  onCancel: (movement: CashMovement) => void;
}

/** A session's movements. A cancelled movement stays listed (struck through); only an active manual one in an open session can be cancelled — automatic ones follow their source transaction. */
export function CashMovementsTable({ data, canCancel, onCancel }: CashMovementsTableProps) {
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
        {data.map((movement) => {
          const cancelled = movement.status === "CANCELLED";
          const strike = cancelled ? "line-through text-muted-foreground" : "";
          return (
            <TableRow key={movement.id}>
              <TableCell className="whitespace-nowrap">{formatDateTimeFr(movement.occurred_at)}</TableCell>
              <TableCell className="whitespace-nowrap">{CASH_MOVEMENT_TYPE_LABELS[movement.movement_type]}</TableCell>
              <TableCell className="whitespace-nowrap">{movement.reference ?? "—"}</TableCell>
              <TableCell className="max-w-56 truncate" title={movement.description ?? undefined}>
                {movement.description ?? "—"}
              </TableCell>
              <TableCell className={`whitespace-nowrap font-medium ${strike || "text-success"}`}>{movement.direction === "IN" ? formatPriceFr(movement.amount) : ""}</TableCell>
              <TableCell className={`whitespace-nowrap font-medium ${strike || "text-destructive"}`}>{movement.direction === "OUT" ? formatPriceFr(movement.amount) : ""}</TableCell>
              <TableCell>{movement.created_by_name}</TableCell>
              <TableCell>
                <Badge variant={cancelled ? "secondary" : "success"} title={movement.cancel_reason ?? undefined}>
                  {cancelled ? "Annulé" : "Actif"}
                </Badge>
              </TableCell>
              <TableCell>
                {canCancel && !cancelled && MANUAL_TYPES.has(movement.movement_type) ? (
                  <Button variant="destructive" size="sm" onClick={() => onCancel(movement)} aria-label={`Annuler le mouvement ${movement.id}`}>
                    <Ban />
                    Annuler
                  </Button>
                ) : null}
              </TableCell>
            </TableRow>
          );
        })}
      </TableBody>
    </Table>
  );
}
