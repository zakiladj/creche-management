import { Pencil, Trash2 } from "lucide-react";

import { Button } from "@/components/ui/button";

import type { ScheduleEntryRow } from "../types/schedule";

interface ScheduleEntryCardProps {
  entry: ScheduleEntryRow;
  onEdit: () => void;
  onDelete: () => void;
}

/**
 * One compact schedule-entry card for the weekly grid — exactly the
 * fields this phase's own spec named (start–end time, activity,
 * class, responsible employee), nothing heavier. `Pencil`/`Trash2`
 * icon buttons follow the project's existing View/Edit/Archive
 * convention (rules 61/62): Edit is a neutral outline button, Delete
 * is the only destructive (red) one.
 */
export function ScheduleEntryCard({ entry, onEdit, onDelete }: ScheduleEntryCardProps) {
  return (
    <div className="flex flex-col gap-1 rounded-md border border-border bg-card p-2.5 text-sm">
      <div className="flex items-start justify-between gap-2">
        <span className="font-medium text-foreground">
          {entry.start_time} – {entry.end_time}
        </span>
        <div className="flex shrink-0 gap-1">
          <Button variant="outline" size="icon-sm" aria-label={`Modifier ${entry.activity_name}`} onClick={onEdit}>
            <Pencil className="size-3.5" />
          </Button>
          <Button variant="destructive" size="icon-sm" aria-label={`Supprimer ${entry.activity_name}`} onClick={onDelete}>
            <Trash2 className="size-3.5" />
          </Button>
        </div>
      </div>
      <span className="text-foreground">{entry.activity_name}</span>
      <span className="text-xs text-muted-foreground">{entry.class_name}</span>
      <span className="text-xs text-muted-foreground">
        {entry.employee_first_name} {entry.employee_last_name}
      </span>
    </div>
  );
}
