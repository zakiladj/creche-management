import { useState } from "react";
import { Loader2, Unlink } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";

import { useRemoveChildFromClass } from "../hooks/use-remove-child-from-class";
import type { Child } from "../types/child";

interface RemoveClassDialogProps {
  childId: number;
  /** Called after the child has been removed from their class, so the caller can close the dialog and refresh (rule 54). */
  onRemoved: (child: Child) => void;
}

/**
 * "Retirer de la classe" confirmation dialog on the Child Detail page
 * (Phase 10.3), mirroring `DissociateParentDialog`'s shape: a
 * confirmation step in front of `useRemoveChildFromClass`. Only ever
 * clears this child's own `class_id` — the `Class` row and every other
 * child assigned to it are untouched.
 */
export function RemoveClassDialog({ childId, onRemoved }: RemoveClassDialogProps) {
  const [open, setOpen] = useState(false);
  const { removeChildFromClass, loading } = useRemoveChildFromClass();

  async function handleConfirm() {
    try {
      const child = await removeChildFromClass(childId);
      setOpen(false);
      onRemoved(child);
    } catch (err) {
      console.error("[children] remove_child_from_class failed:", err);
      toast.error("Impossible de retirer l'enfant de sa classe.");
    }
  }

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger render={<Button variant="destructive" size="sm" />}>
        <Unlink className="size-3.5" />
        Retirer de la classe
      </DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Retirer de la classe</DialogTitle>
          <DialogDescription>
            La place occupée par cet enfant sera libérée. Vous pourrez lui assigner une nouvelle classe à tout
            moment.
          </DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="outline" onClick={() => setOpen(false)} disabled={loading}>
            Annuler
          </Button>
          <Button variant="destructive" onClick={() => void handleConfirm()} disabled={loading}>
            {loading ? <Loader2 className="size-3.5 animate-spin" /> : <Unlink className="size-3.5" />}
            Confirmer
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
