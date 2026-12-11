import { useState } from "react";
import { Link } from "react-router";
import { Plus, UserPlus, Users } from "lucide-react";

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

import { ParentSelector } from "./parent-selector";
import type { ChildParent, ParentRelation } from "../types/child-parent";

const RELATION_TEXT: Record<
  ParentRelation,
  {
    triggerLabel: string;
    chooseDescription: string;
    createLabel: string;
    associateLabel: string;
    associateTitle: string;
    associateDescription: string;
  }
> = {
  Father: {
    triggerLabel: "Ajouter le père",
    chooseDescription: "Choisissez comment ajouter le père de cet enfant.",
    createLabel: "Créer un nouveau père",
    associateLabel: "Associer un père existant",
    associateTitle: "Associer un père existant",
    associateDescription:
      "Recherchez un parent déjà enregistré et associez-le à cet enfant en tant que père.",
  },
  Mother: {
    triggerLabel: "Ajouter la mère",
    chooseDescription: "Choisissez comment ajouter la mère de cet enfant.",
    createLabel: "Créer une nouvelle mère",
    associateLabel: "Associer une mère existante",
    associateTitle: "Associer une mère existante",
    associateDescription:
      "Recherchez un parent déjà enregistré et associez-le à cet enfant en tant que mère.",
  },
};

interface AddParentDialogProps {
  childId: number;
  relation: ParentRelation;
  triggerAriaLabel: string;
  /** Called after a successful association, so the caller can re-fetch `child_parents` and close the dialog. */
  onAssociated: () => void;
}

/**
 * "Ajouter le père"/"Ajouter la mère" entry point on the Child Profile
 * (Step 9.7.2). Offers two paths, both reusing existing flows rather
 * than duplicating any creation/linking logic:
 * - "Créer un nouveau père/mère" — a plain navigation to `NewParentPage`
 *   with `?childId=&relation=` (unchanged from Step 9.7.1, which already
 *   creates the parent and auto-links it).
 * - "Associer un père/mère existant(e)" — switches this same dialog to
 *   `ParentSelector` (Step 9.7.2), which links an *existing* parent
 *   without ever creating or touching the `Parent` record itself.
 */
export function AddParentDialog({ childId, relation, triggerAriaLabel, onAssociated }: AddParentDialogProps) {
  const [open, setOpen] = useState(false);
  const [mode, setMode] = useState<"choice" | "select">("choice");
  const text = RELATION_TEXT[relation];

  function handleOpenChange(nextOpen: boolean) {
    setOpen(nextOpen);
    if (!nextOpen) setMode("choice"); // reset for the next time this dialog opens
  }

  function handleAssociated(_link: ChildParent) {
    setOpen(false);
    setMode("choice");
    onAssociated();
  }

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogTrigger render={<Button variant="default" size="sm" aria-label={triggerAriaLabel} />}>
        <Plus className="size-3.5" />
        {text.triggerLabel}
      </DialogTrigger>
      <DialogContent className={mode === "select" ? "sm:max-w-2xl" : undefined}>
        {mode === "choice" ? (
          <>
            <DialogHeader>
              <DialogTitle>{text.triggerLabel}</DialogTitle>
              <DialogDescription>{text.chooseDescription}</DialogDescription>
            </DialogHeader>
            <div className="flex flex-col gap-2">
              <Button variant="default" render={<Link to={`/parents/new?childId=${childId}&relation=${relation}`} />}>
                <UserPlus className="size-4" />
                {text.createLabel}
              </Button>
              <Button variant="outline" onClick={() => setMode("select")}>
                <Users className="size-4" />
                {text.associateLabel}
              </Button>
            </div>
          </>
        ) : (
          <>
            <DialogHeader>
              <DialogTitle>{text.associateTitle}</DialogTitle>
              <DialogDescription>{text.associateDescription}</DialogDescription>
            </DialogHeader>
            <ParentSelector childId={childId} relation={relation} onAssociated={handleAssociated} />
            <DialogFooter>
              <Button variant="ghost" onClick={() => setMode("choice")}>
                Retour
              </Button>
            </DialogFooter>
          </>
        )}
      </DialogContent>
    </Dialog>
  );
}
