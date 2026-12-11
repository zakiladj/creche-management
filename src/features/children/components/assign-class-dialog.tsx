import { useState } from "react";
import { School } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";

import { ClassSelector } from "./class-selector";
import type { Child } from "../types/child";

interface AssignClassDialogProps {
  childId: number;
  currentClassId?: number | null;
  triggerLabel: string;
  /** Called once the child has been assigned, so the caller can close the dialog and refresh the child (rule 54). */
  onAssigned: (child: Child) => void;
}

/**
 * "Assigner une classe" action on the Child Detail page (Phase 10.3),
 * mirroring `ReplaceParentDialog`'s "no choice step, straight to
 * selection" shape — it opens `ClassSelector` directly rather than
 * navigating to the Edit page, so the dedicated `assign_child_to_class`
 * command gets a real UI consumer distinct from the general `ChildForm`
 * "Classe" field.
 */
export function AssignClassDialog({ childId, currentClassId, triggerLabel, onAssigned }: AssignClassDialogProps) {
  const [open, setOpen] = useState(false);

  function handleAssigned(child: Child) {
    setOpen(false);
    onAssigned(child);
  }

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger render={<Button variant="outline" size="sm" />}>
        <School className="size-3.5" />
        {triggerLabel}
      </DialogTrigger>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>Assigner une classe</DialogTitle>
          <DialogDescription>
            Choisissez la classe à laquelle affecter cet enfant. Une classe déjà complète ne peut pas être
            sélectionnée.
          </DialogDescription>
        </DialogHeader>
        <ClassSelector childId={childId} excludeClassId={currentClassId} onAssigned={handleAssigned} />
      </DialogContent>
    </Dialog>
  );
}
