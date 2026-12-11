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

import { useRemoveParentFromChild } from "../hooks/use-remove-parent-from-child";
import type { ChildParent, ParentRelation } from "../types/child-parent";

const DISSOCIATE_TEXT: Record<ParentRelation, { title: string; description: string }> = {
  Father: {
    title: "Dissocier le père",
    description:
      "Le père restera enregistré dans la liste des parents — seul le lien avec cet enfant sera retiré.",
  },
  Mother: {
    title: "Dissocier la mère",
    description:
      "La mère restera enregistrée dans la liste des parents — seul le lien avec cet enfant sera retiré.",
  },
};

interface DissociateParentDialogProps {
  link: ChildParent;
  relation: ParentRelation;
  triggerAriaLabel: string;
  /** Called after a successful dissociation, so the caller can re-fetch `child_parents` and close the dialog. */
  onDissociated: () => void;
}

/**
 * "Dissocier" action on a linked father/mother row (Step 9.7.3): a
 * confirmation step (reusing the same `Dialog` primitive as
 * `AddParentDialog`/`ReplaceParentDialog`) in front of
 * `useRemoveParentFromChild(link.id)`. **Only ever removes the one
 * `child_parents` row** — the `Parent` record, the `Child` record, and
 * any `ParentDocument` are never touched by this action; the parent
 * simply stops being linked to this particular child and remains fully
 * visible/searchable in `ParentsPage`/`ParentSelector`.
 */
export function DissociateParentDialog({ link, relation, triggerAriaLabel, onDissociated }: DissociateParentDialogProps) {
  const [open, setOpen] = useState(false);
  const { removeParentFromChild, loading } = useRemoveParentFromChild();
  const text = DISSOCIATE_TEXT[relation];

  async function handleConfirm() {
    try {
      await removeParentFromChild(link.id);
      setOpen(false);
      onDissociated();
    } catch (err) {
      console.error("[parents] remove_parent_from_child_command failed:", err);
      toast.error("Impossible de dissocier ce parent.");
    }
  }

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger render={<Button variant="destructive" size="sm" aria-label={triggerAriaLabel} />}>
        <Unlink className="size-3.5" />
        Dissocier
      </DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{text.title}</DialogTitle>
          <DialogDescription>{text.description}</DialogDescription>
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
