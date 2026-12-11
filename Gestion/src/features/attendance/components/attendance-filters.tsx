import { RotateCcw } from "lucide-react";

import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

import { STATUS_LABELS } from "../lib/attendance-format";
import type { AttendanceStatus } from "../types/attendance";
import type { ClassWithStats } from "@/features/classes/types/class";

/** Sentinel for "no filter" (rule 52) — never sent to the backend as-is. */
export const ALL_CLASSES = "ALL" as const;
export type ClassFilterValue = number | typeof ALL_CLASSES;

export const ALL_STATUSES = "ALL" as const;
export type StatusFilterValue = AttendanceStatus | typeof ALL_STATUSES;

const STATUS_FILTER_LABELS: Record<StatusFilterValue, string> = {
  [ALL_STATUSES]: "Tous les statuts",
  ...STATUS_LABELS,
};

const CURRENT_YEAR = new Date().getFullYear();

interface AttendanceFiltersProps {
  classId: ClassFilterValue;
  onClassIdChange: (value: ClassFilterValue) => void;
  classes: ClassWithStats[];
  classesLoading: boolean;
  status: StatusFilterValue;
  onStatusChange: (value: StatusFilterValue) => void;
  dateFrom: string;
  onDateFromChange: (value: string) => void;
  dateTo: string;
  onDateToChange: (value: string) => void;
  onReset: () => void;
}

/** Class + Status + date range filters for the Attendance History page — all sent server-side (rule 44), combined with pagination by the page itself. Mirrors `FinancialTransactionsFilters`'s exact shape. */
export function AttendanceFilters({
  classId,
  onClassIdChange,
  classes,
  classesLoading,
  status,
  onStatusChange,
  dateFrom,
  onDateFromChange,
  dateTo,
  onDateToChange,
  onReset,
}: AttendanceFiltersProps) {
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
        <Select
          value={String(classId)}
          onValueChange={(value) => onClassIdChange(!value || value === ALL_CLASSES ? ALL_CLASSES : Number(value))}
        >
          <SelectTrigger className="w-full sm:w-52" disabled={classesLoading} aria-label="Filtrer par classe">
            <SelectValue placeholder="Toutes les classes">
              {(raw: string) => {
                if (raw === ALL_CLASSES) return "Toutes les classes";
                return classes.find((klass) => String(klass.id) === raw)?.name ?? "Toutes les classes";
              }}
            </SelectValue>
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL_CLASSES}>Toutes les classes</SelectItem>
            {classes.map((klass) => (
              <SelectItem key={klass.id} value={String(klass.id)}>
                {klass.name}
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
            <SelectItem value={ALL_STATUSES}>Tous les statuts</SelectItem>
            <SelectItem value="PRESENT">{STATUS_LABELS.PRESENT}</SelectItem>
            <SelectItem value="ABSENT">{STATUS_LABELS.ABSENT}</SelectItem>
            <SelectItem value="LATE">{STATUS_LABELS.LATE}</SelectItem>
            <SelectItem value="EXCUSED">{STATUS_LABELS.EXCUSED}</SelectItem>
          </SelectContent>
        </Select>

        <Button variant="outline" onClick={onReset} aria-label="Réinitialiser les filtres">
          <RotateCcw className="size-3.5" />
          Réinitialiser
        </Button>
      </div>

      <div className="flex flex-col gap-2">
        <Label>Période — du</Label>
        <div className="grid grid-cols-1 gap-2 sm:grid-cols-2 sm:max-w-md">
          <FrenchDateSelect
            idPrefix="attendance-filter-date-from"
            value={dateFrom}
            onChange={onDateFromChange}
            minYear={CURRENT_YEAR - 3}
            maxYear={CURRENT_YEAR + 3}
          />
          <FrenchDateSelect
            idPrefix="attendance-filter-date-to"
            value={dateTo}
            onChange={onDateToChange}
            minYear={CURRENT_YEAR - 3}
            maxYear={CURRENT_YEAR + 3}
          />
        </div>
      </div>
    </div>
  );
}
