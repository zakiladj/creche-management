import { RotateCcw, Search } from "lucide-react";

import type { ClassWithStats } from "@/features/classes/types/class";
import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

import type { SubscriptionOverviewStatus } from "../types/subscription";

/** Sentinel for "no filter" (rule 52) — never sent to the backend as-is. */
export const ALL_CLASSES = "ALL" as const;
export type ClassFilterValue = number | typeof ALL_CLASSES;

export const ALL_STATUSES = "ALL" as const;
export type StatusFilterValue = SubscriptionOverviewStatus | typeof ALL_STATUSES;

const STATUS_FILTER_LABELS: Record<StatusFilterValue, string> = {
  [ALL_STATUSES]: "Tous les statuts",
  ACTIVE: "🟢 Actif",
  EXPIRING_SOON: "🟠 Expire bientôt",
  EXPIRED: "🔴 Expiré",
};

const CURRENT_YEAR = new Date().getFullYear();

interface SubscriptionFiltersProps {
  search: string;
  onSearchChange: (value: string) => void;
  classId: ClassFilterValue;
  onClassIdChange: (value: ClassFilterValue) => void;
  classes: ClassWithStats[];
  classesLoading: boolean;
  status: StatusFilterValue;
  onStatusChange: (value: StatusFilterValue) => void;
  startDateFrom: string;
  onStartDateFromChange: (value: string) => void;
  startDateTo: string;
  onStartDateToChange: (value: string) => void;
  endDateFrom: string;
  onEndDateFromChange: (value: string) => void;
  endDateTo: string;
  onEndDateToChange: (value: string) => void;
  onReset: () => void;
}

/**
 * Search + class/status filters + start/end date range filters for the
 * Subscription Monitoring list (Phase 10.6) — all sent server-side
 * (rule 44), combined with pagination by the page itself. Date bounds
 * reuse the existing `FrenchDateSelect` (rule 55) rather than a native
 * `<input type="date">`, which this project has never introduced
 * anywhere else. "Réinitialiser" is the only way to clear an
 * already-chosen date back to empty (`FrenchDateSelect` itself has no
 * per-field clear control).
 */
export function SubscriptionFilters({
  search,
  onSearchChange,
  classId,
  onClassIdChange,
  classes,
  classesLoading,
  status,
  onStatusChange,
  startDateFrom,
  onStartDateFromChange,
  startDateTo,
  onStartDateToChange,
  endDateFrom,
  onEndDateFromChange,
  endDateTo,
  onEndDateToChange,
  onReset,
}: SubscriptionFiltersProps) {
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
        <div className="relative w-full sm:max-w-sm">
          <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
          <Input
            value={search}
            onChange={(event) => onSearchChange(event.target.value)}
            placeholder="Rechercher par nom ou prénom de l'enfant..."
            className="pl-8"
            aria-label="Rechercher un enfant"
          />
        </div>

        <div className="flex flex-col gap-2 sm:flex-row">
          <Select
            value={String(classId)}
            onValueChange={(value) => onClassIdChange(!value || value === ALL_CLASSES ? ALL_CLASSES : Number(value))}
          >
            <SelectTrigger className="w-full sm:w-48" disabled={classesLoading} aria-label="Filtrer par classe">
              <SelectValue placeholder="Toutes les classes">
                {(raw: string) => {
                  if (raw === ALL_CLASSES) return "Toutes les classes";
                  return classes.find((cls) => String(cls.id) === raw)?.name ?? "Toutes les classes";
                }}
              </SelectValue>
            </SelectTrigger>
            <SelectContent>
              <SelectItem value={ALL_CLASSES}>Toutes les classes</SelectItem>
              {classes.map((cls) => (
                <SelectItem key={cls.id} value={String(cls.id)}>
                  {cls.name}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>

          <Select value={status} onValueChange={(value) => onStatusChange(value as StatusFilterValue)}>
            <SelectTrigger className="w-full sm:w-44" aria-label="Filtrer par statut">
              <SelectValue placeholder="Tous les statuts">
                {(value: StatusFilterValue) => STATUS_FILTER_LABELS[value] ?? "Tous les statuts"}
              </SelectValue>
            </SelectTrigger>
            <SelectContent>
              {(Object.keys(STATUS_FILTER_LABELS) as StatusFilterValue[]).map((value) => (
                <SelectItem key={value} value={value}>
                  {STATUS_FILTER_LABELS[value]}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>

          <Button variant="outline" onClick={onReset} aria-label="Réinitialiser les filtres">
            <RotateCcw className="size-3.5" />
            Réinitialiser
          </Button>
        </div>
      </div>

      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <div className="flex flex-col gap-2">
          <Label>Date début — de</Label>
          <div className="grid grid-cols-2 gap-2">
            <FrenchDateSelect
              idPrefix="subscriptions-filter-start-from"
              value={startDateFrom}
              onChange={onStartDateFromChange}
              minYear={CURRENT_YEAR - 3}
              maxYear={CURRENT_YEAR + 3}
            />
            <FrenchDateSelect
              idPrefix="subscriptions-filter-start-to"
              value={startDateTo}
              onChange={onStartDateToChange}
              minYear={CURRENT_YEAR - 3}
              maxYear={CURRENT_YEAR + 3}
            />
          </div>
        </div>

        <div className="flex flex-col gap-2">
          <Label>Date fin — de</Label>
          <div className="grid grid-cols-2 gap-2">
            <FrenchDateSelect
              idPrefix="subscriptions-filter-end-from"
              value={endDateFrom}
              onChange={onEndDateFromChange}
              minYear={CURRENT_YEAR - 3}
              maxYear={CURRENT_YEAR + 3}
            />
            <FrenchDateSelect
              idPrefix="subscriptions-filter-end-to"
              value={endDateTo}
              onChange={onEndDateToChange}
              minYear={CURRENT_YEAR - 3}
              maxYear={CURRENT_YEAR + 3}
            />
          </div>
        </div>
      </div>
    </div>
  );
}
