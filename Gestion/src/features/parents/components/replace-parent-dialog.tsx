import { useState } from "react";
import { Repeat } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";

import { ParentSelector } from "./parent-selector";
import { useRemoveParentFromChild } from "../hooks/use-remove-parent-from-child";
import type { ChildParent, ParentRelation } from "../types/child-parent";

const REPLACE_TEXT: Record<ParentRelation, { triggerLabel: string; description: string }> = {
  Father: {
    triggerLabel: "Remplacer le père",
    description:
      "Choisissez le nouveau père. L'ancien lien sera automatiquement retiré une fois le nouveau créé.",
  },
  Mother: {
    triggerLabel: "Remplacer la mère",
    description:
      "Choisissez la nouvelle mère. L'ancien lien sera automatiquement retiré une fois le nouveau créé.",
  },
};

interface ReplaceParentDialogProps {
  childId: number;
  relation: ParentRelation;
  /** The `child_parents` link currently in that relation — removed once the new one is created. */
  currentLink: ChildParent;
  triggerAriaLabel: string;
  /** Called after the relation has been replaced, so the caller can re-fetch `child_parents` and close the dialog. */
  onReplaced: () => void;
}

/**
 * "Remplacer le père"/"Remplacer la mère" action on a linked row (Step
 * 9.7.3). Unlike `AddParentDialog`, there is no "create new" choice
 * here — it opens `ParentSelector` directly, per this step's own spec.
 * `ParentSelector`'s `excludeParentId={currentLink.parent_id}` keeps the
 * currently-linked parent out of the list (replacing someone with
 * themselves would only fail against the `UNIQUE(child_id, parent_id,
 * relation)` constraint anyway).
 *
 * Sequencing matters here: the **new** `child_parents` row is created
 * first (inside `ParentSelector`, via the already-existing
 * `useAddParentToChild`), and only once that succeeds is the **old**
 * one removed (`useRemoveParentFromChild(currentLink.id)`) — so a
 * failure removing the old link never leaves the child with zero
 * fathers/mothers; at worst it leaves both linked, surfaced as a
 * non-blocking `toast.warning` (same "one step failing never rolls back
 * an already-successful step" convention `NewParentPage`'s document
 * uploads and Step 9.7.1's auto-link already follow).
 */
export function ReplaceParentDialog({ childId, relation, currentLink, triggerAriaLabel, onReplaced }: ReplaceParentDialogProps) {
  const [open, setOpen] = useState(false);
  const { removeParentFromChild } = useRemoveParentFromChild();
  const text = REPLACE_TEXT[relation];

  async function handleAssociated(newLink: ChildParent) {
    void newLink;
    try {
      await removeParentFromChild(currentLink.id);
    } catch (err) {
      console.error("[parents] remove_parent_from_child_command failed (after replace):", err);
      toast.warning("Le nouveau parent a été associé, mais l'ancien lien n'a pas pu être retiré.");
    }
    setOpen(false);
    onReplaced();
  }

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger render={<Button variant="outline" size="sm" aria-label={triggerAriaLabel} />}>
        <Repeat className="size-3.5" />
        {text.triggerLabel}
      </DialogTrigger>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{text.triggerLabel}</DialogTitle>
          <DialogDescription>{text.description}</DialogDescription>
        </DialogHeader>
        <ParentSelector
          childId={childId}
          relation={relation}
          excludeParentId={currentLink.parent_id}
          onAssociated={(link) => void handleAssociated(link)}
        />
      </DialogContent>
    </Dialog>
  );
}
