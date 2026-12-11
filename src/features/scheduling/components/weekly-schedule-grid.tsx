import { Plus } from "lucide-react";

import { Button } from "@/components/ui/button";

import { ScheduleEntryCard } from "./schedule-entry-card";
import { datesInRange, formatDateFr, WEEKDAY_LABELS_FR, type WeekRange } from "../lib/schedule-format";
import type { ScheduleEntryRow } from "../types/schedule";

interface WeeklyScheduleGridProps {
  week: WeekRange;
  entries: ScheduleEntryRow[];
  onAdd: (date: string) => void;
  onEdit: (entry: ScheduleEntryRow) => void;
  onDelete: (entry: ScheduleEntryRow) => void;
}

/**
 * The lightweight weekly display itself — a plain CSS grid (no
 * calendar/timeline library, per this phase's own hard performance
 * requirement), one column per day Sunday→Saturday (the Planning
 * module's own canonical week convention), each showing that
 * day's entries (already sorted `schedule_date ASC, start_time ASC`
 * by the backend — grouping here preserves that order, it never
 * re-sorts) plus a per-day "+ Ajouter" entry point. Responsive
 * (`grid-cols-1` → `sm:grid-cols-2` → `lg:grid-cols-7`) so the grid
 * never causes horizontal overflow at 1366×768 or narrower.
 */
export function WeeklyScheduleGrid({ week, entries, onAdd, onEdit, onDelete }: WeeklyScheduleGridProps) {
  const dates = datesInRange(week);

  return (
    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-7">
      {dates.map((date, index) => {
        const dayEntries = entries.filter((entry) => entry.schedule_date === date);
        return (
          <div key={date} className="flex flex-col gap-2 rounded-md border border-border bg-muted/30 p-2">
            <div className="flex flex-col">
              <span className="text-sm font-semibold text-foreground">{WEEKDAY_LABELS_FR[index]}</span>
              <span className="text-xs text-muted-foreground">{formatDateFr(date)}</span>
            </div>

            <div className="flex flex-col gap-2">
              {dayEntries.map((entry) => (
                <ScheduleEntryCard key={entry.id} entry={entry} onEdit={() => onEdit(entry)} onDelete={() => onDelete(entry)} />
              ))}
            </div>

            <Button variant="outline" size="sm" className="justify-start" onClick={() => onAdd(date)}>
              <Plus className="size-3.5" />
              Ajouter
            </Button>
          </div>
        );
      })}
    </div>
  );
}
