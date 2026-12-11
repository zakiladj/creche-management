import { Search } from "lucide-react";

import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import type { UserWithPermissions } from "@/features/users/types/user";

import { ALL_AUDIT_ACTIONS, ALL_AUDIT_MODULES, AUDIT_ACTION_LABELS, AUDIT_MODULE_LABELS } from "../lib/audit-format";
import type { AuditAction, AuditModule } from "../types/audit";

export const ALL = "ALL" as const;
export type UserFilterValue = number | typeof ALL;
export type ModuleFilterValue = AuditModule | typeof ALL;
export type ActionFilterValue = AuditAction | typeof ALL;

const CURRENT_YEAR = new Date().getFullYear();
const DATE_RANGE = { minYear: CURRENT_YEAR - 5, maxYear: CURRENT_YEAR + 1 };

interface AuditFiltersProps {
  users: UserWithPermissions[];
  search: string;
  onSearchChange: (value: string) => void;
  userId: UserFilterValue;
  onUserIdChange: (value: UserFilterValue) => void;
  module: ModuleFilterValue;
  onModuleChange: (value: ModuleFilterValue) => void;
  action: ActionFilterValue;
  onActionChange: (value: ActionFilterValue) => void;
  dateFrom: string;
  onDateFromChange: (value: string) => void;
  dateTo: string;
  onDateToChange: (value: string) => void;
  onReset: () => void;
}

/**
 * Every filter here is sent straight to `list_audit_logs_command`
 * (rule 44) — nothing is filtered in React. Date bounds reuse the
 * existing `FrenchDateSelect` (rule 55), the same convention every
 * other date-range filter in this project already follows, never a
 * native `<input type="date">`.
 */
export function AuditFilters({ users, search, onSearchChange, userId, onUserIdChange, module, onModuleChange, action, onActionChange, dateFrom, onDateFromChange, dateTo, onDateToChange, onReset }: AuditFiltersProps) {
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
        <div className="relative w-full sm:max-w-sm">
          <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
          <Input value={search} onChange={(event) => onSearchChange(event.target.value)} placeholder="Rechercher un utilisateur ou un élément..." className="pl-8" />
        </div>
        <Button variant="ghost" size="sm" onClick={onReset}>
          Réinitialiser
        </Button>
      </div>

      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <div className="flex flex-col gap-1.5">
          <Label htmlFor="audit-filter-user">Utilisateur</Label>
          <Select value={userId === ALL ? ALL : String(userId)} onValueChange={(value) => onUserIdChange(value === ALL ? ALL : Number(value))}>
            <SelectTrigger id="audit-filter-user" className="w-full">
              <SelectValue placeholder="Tous" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value={ALL}>Tous</SelectItem>
              {users.map((entry) => (
                <SelectItem key={entry.user.id} value={String(entry.user.id)}>
                  {entry.user.full_name}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>

        <div className="flex flex-col gap-1.5">
          <Label htmlFor="audit-filter-module">Module</Label>
          <Select value={module} onValueChange={(value) => onModuleChange(value as ModuleFilterValue)}>
            <SelectTrigger id="audit-filter-module" className="w-full">
              <SelectValue placeholder="Tous">{(value: ModuleFilterValue) => (value === ALL ? "Tous" : AUDIT_MODULE_LABELS[value])}</SelectValue>
            </SelectTrigger>
            <SelectContent>
              <SelectItem value={ALL}>Tous</SelectItem>
              {ALL_AUDIT_MODULES.map((option) => (
                <SelectItem key={option} value={option}>
                  {AUDIT_MODULE_LABELS[option]}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>

        <div className="flex flex-col gap-1.5">
          <Label htmlFor="audit-filter-action">Action</Label>
          <Select value={action} onValueChange={(value) => onActionChange(value as ActionFilterValue)}>
            <SelectTrigger id="audit-filter-action" className="w-full">
              <SelectValue placeholder="Toutes">{(value: ActionFilterValue) => (value === ALL ? "Toutes" : AUDIT_ACTION_LABELS[value])}</SelectValue>
            </SelectTrigger>
            <SelectContent>
              <SelectItem value={ALL}>Toutes</SelectItem>
              {ALL_AUDIT_ACTIONS.map((option) => (
                <SelectItem key={option} value={option}>
                  {AUDIT_ACTION_LABELS[option]}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
      </div>

      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <div className="flex flex-col gap-1.5">
          <Label>Du</Label>
          <FrenchDateSelect value={dateFrom} onChange={onDateFromChange} minYear={DATE_RANGE.minYear} maxYear={DATE_RANGE.maxYear} idPrefix="audit-date-from" />
        </div>
        <div className="flex flex-col gap-1.5">
          <Label>Au</Label>
          <FrenchDateSelect value={dateTo} onChange={onDateToChange} minYear={DATE_RANGE.minYear} maxYear={DATE_RANGE.maxYear} idPrefix="audit-date-to" />
        </div>
      </div>
    </div>
  );
}
