import { Search } from "lucide-react";

import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import type { ChildStatus } from "../types/child";
import { STATUS_LABELS } from "../lib/child-format";

/** Sentinel for "no status filter" — never sent to the backend as-is. */
export const ALL_STATUSES = "ALL" as const;
export type StatusFilterValue = ChildStatus | typeof ALL_STATUSES;

/**
 * `Select.Value` displays the raw selected value by default (e.g. "ALL",
 * "ACTIVE") unless given a formatting function — it does not look up the
 * matching `SelectItem`'s children on its own. This map is that formatter,
 * so the trigger always shows French text, never a raw enum/sentinel value.
 */
const STATUS_FILTER_LABELS: Record<StatusFilterValue, string> = {
  [ALL_STATUSES]: "Tous les statuts",
  ACTIVE: STATUS_LABELS.ACTIVE,
  INACTIVE: STATUS_LABELS.INACTIVE,
  ARCHIVED: STATUS_LABELS.ARCHIVED,
};

interface ChildrenToolbarProps {
  search: string;
  onSearchChange: (value: string) => void;
  status: StatusFilterValue;
  onStatusChange: (value: StatusFilterValue) => void;
}

export function ChildrenToolbar({
  search,
  onSearchChange,
  status,
  onStatusChange,
}: ChildrenToolbarProps) {
  return (
    <div className="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
      <div className="relative w-full sm:max-w-sm">
        <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
        <Input
          value={search}
          onChange={(event) => onSearchChange(event.target.value)}
          placeholder="Rechercher par nom ou numéro d'inscription..."
          className="pl-8"
          aria-label="Rechercher un enfant"
        />
      </div>

      <Select
        value={status}
        onValueChange={(value) => onStatusChange(value as StatusFilterValue)}
      >
        <SelectTrigger className="w-full sm:w-48" aria-label="Filtrer par statut">
          <SelectValue placeholder="Tous les statuts">
            {(value: StatusFilterValue) => STATUS_FILTER_LABELS[value] ?? "Tous les statuts"}
          </SelectValue>
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={ALL_STATUSES}>Tous les statuts</SelectItem>
          <SelectItem value="ACTIVE">{STATUS_LABELS.ACTIVE}</SelectItem>
          <SelectItem value="INACTIVE">{STATUS_LABELS.INACTIVE}</SelectItem>
          <SelectItem value="ARCHIVED">{STATUS_LABELS.ARCHIVED}</SelectItem>
        </SelectContent>
      </Select>
    </div>
  );
}
