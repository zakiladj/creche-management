import { Search } from "lucide-react";

import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

import { EMPLOYEE_STATUS_LABELS, EMPLOYEE_TYPE_LABELS } from "../lib/employee-format";
import { EMPLOYEE_STATUSES, EMPLOYEE_TYPES } from "../schemas/employee-schema";
import type { EmployeeStatus, EmployeeType } from "../types/employee";

/** Sentinel for "no filter" — never sent to the backend as-is (rule 52). */
export const ALL_TYPES = "ALL" as const;
export type EmployeeTypeFilterValue = EmployeeType | typeof ALL_TYPES;

export const ALL_STATUSES = "ALL" as const;
export type EmployeeStatusFilterValue = EmployeeStatus | typeof ALL_STATUSES;

/**
 * `Select.Value` displays the raw selected value by default unless
 * given a formatting function — these maps are that formatter, so the
 * trigger always shows French text, never a raw enum/sentinel value
 * (mirrors `ChildrenToolbar`'s own `STATUS_FILTER_LABELS`).
 */
const TYPE_FILTER_LABELS: Record<EmployeeTypeFilterValue, string> = {
  [ALL_TYPES]: "Tous les types",
  ...EMPLOYEE_TYPE_LABELS,
};

const STATUS_FILTER_LABELS: Record<EmployeeStatusFilterValue, string> = {
  [ALL_STATUSES]: "Tous les statuts",
  ...EMPLOYEE_STATUS_LABELS,
};

interface EmployeesToolbarProps {
  search: string;
  onSearchChange: (value: string) => void;
  employeeType: EmployeeTypeFilterValue;
  onEmployeeTypeChange: (value: EmployeeTypeFilterValue) => void;
  status: EmployeeStatusFilterValue;
  onStatusChange: (value: EmployeeStatusFilterValue) => void;
}

/**
 * Search + type/status filters (Phase 10.1.1) — mirrors
 * `ChildrenToolbar`'s exact `Select`-with-"ALL"-sentinel pattern,
 * applied twice. Lets the user do exactly what this phase's own future
 * requirement named as an example: "show only active teachers" (select
 * "Enseignant(e)" + "Actif").
 */
export function EmployeesToolbar({
  search,
  onSearchChange,
  employeeType,
  onEmployeeTypeChange,
  status,
  onStatusChange,
}: EmployeesToolbarProps) {
  return (
    <div className="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
      <div className="relative w-full sm:max-w-sm">
        <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
        <Input
          value={search}
          onChange={(event) => onSearchChange(event.target.value)}
          placeholder="Rechercher par nom ou téléphone..."
          className="pl-8"
          aria-label="Rechercher un employé"
        />
      </div>

      <div className="flex flex-col gap-2 sm:flex-row">
        <Select
          value={employeeType}
          onValueChange={(value) => onEmployeeTypeChange(value as EmployeeTypeFilterValue)}
        >
          <SelectTrigger className="w-full sm:w-48" aria-label="Filtrer par type d'employé">
            <SelectValue placeholder="Tous les types">
              {(value: EmployeeTypeFilterValue) => TYPE_FILTER_LABELS[value] ?? "Tous les types"}
            </SelectValue>
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL_TYPES}>Tous les types</SelectItem>
            {EMPLOYEE_TYPES.map((type) => (
              <SelectItem key={type} value={type}>
                {EMPLOYEE_TYPE_LABELS[type]}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>

        <Select value={status} onValueChange={(value) => onStatusChange(value as EmployeeStatusFilterValue)}>
          <SelectTrigger className="w-full sm:w-40" aria-label="Filtrer par statut">
            <SelectValue placeholder="Tous les statuts">
              {(value: EmployeeStatusFilterValue) => STATUS_FILTER_LABELS[value] ?? "Tous les statuts"}
            </SelectValue>
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL_STATUSES}>Tous les statuts</SelectItem>
            {EMPLOYEE_STATUSES.map((employeeStatus) => (
              <SelectItem key={employeeStatus} value={employeeStatus}>
                {EMPLOYEE_STATUS_LABELS[employeeStatus]}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
    </div>
  );
}
