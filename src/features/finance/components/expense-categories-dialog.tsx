import { useState } from "react";
import { Check, Loader2, Pencil, Plus, Power, X } from "lucide-react";
import { toast } from "sonner";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";

import { createExpenseCategory, setExpenseCategoryActive, updateExpenseCategory } from "../api/expenses-api";
import { toExpenseErrorMessage } from "../lib/expense-format";
import type { FinancialCategory } from "../types/finance";

interface ExpenseCategoriesDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  categories: FinancialCategory[];
  /** Read-only list for a user without FINANCE manage rights. */
  canManage: boolean;
  onChanged: () => void;
}

/**
 * "Gérer les catégories" — a compact list/create/rename/deactivate
 * dialog. A category is never deleted: deactivating hides it from new
 * charges while every historical charge keeps resolving its name.
 */
export function ExpenseCategoriesDialog({ open, onOpenChange, categories, canManage, onChanged }: ExpenseCategoriesDialogProps) {
  const [newName, setNewName] = useState("");
  const [editingId, setEditingId] = useState<number | null>(null);
  const [editingName, setEditingName] = useState("");
  const [busy, setBusy] = useState(false);

  async function run(action: () => Promise<unknown>, success: string) {
    if (busy) return;
    setBusy(true);
    try {
      await action();
      toast.success(success);
      onChanged();
    } catch (err) {
      console.error("[finance] expense category action failed:", err);
      toast.error(toExpenseErrorMessage(err, "Impossible d'enregistrer la catégorie."));
    } finally {
      setBusy(false);
    }
  }

  async function handleCreate() {
    if (!newName.trim()) return;
    await run(async () => {
      await createExpenseCategory(newName);
      setNewName("");
    }, "Catégorie créée.");
  }

  async function handleRename(id: number) {
    await run(async () => {
      await updateExpenseCategory(id, editingName);
      setEditingId(null);
    }, "Catégorie modifiée.");
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Catégories de charges</DialogTitle>
          <DialogDescription>Une catégorie désactivée n'est plus proposée pour une nouvelle charge, mais reste visible sur l'historique.</DialogDescription>
        </DialogHeader>

        {canManage ? (
          <form
            className="flex gap-2"
            onSubmit={(event) => {
              event.preventDefault();
              void handleCreate();
            }}
          >
            <Input value={newName} onChange={(event) => setNewName(event.target.value)} placeholder="Nouvelle catégorie" aria-label="Nom de la nouvelle catégorie" maxLength={100} />
            <Button type="submit" disabled={busy || !newName.trim()}>
              {busy ? <Loader2 className="size-3.5 animate-spin" /> : <Plus className="size-3.5" />}
              Ajouter
            </Button>
          </form>
        ) : null}

        <ul className="flex max-h-72 flex-col gap-1.5 overflow-y-auto">
          {categories.map((category) => (
            <li key={category.id} className="flex items-center gap-2 rounded-md border border-border px-2.5 py-1.5">
              {editingId === category.id ? (
                <>
                  <Input value={editingName} onChange={(event) => setEditingName(event.target.value)} aria-label="Nouveau nom" maxLength={100} className="h-7" />
                  <Button size="icon-sm" variant="outline" disabled={busy || !editingName.trim()} onClick={() => void handleRename(category.id)} aria-label="Valider le nom">
                    <Check className="size-3.5" />
                  </Button>
                  <Button size="icon-sm" variant="ghost" onClick={() => setEditingId(null)} aria-label="Annuler la modification">
                    <X className="size-3.5" />
                  </Button>
                </>
              ) : (
                <>
                  <span className="flex-1 truncate text-sm text-foreground">{category.name}</span>
                  <Badge variant={category.is_active ? "success" : "secondary"}>{category.is_active ? "Active" : "Inactive"}</Badge>
                  {canManage ? (
                    <>
                      <Button
                        size="icon-sm"
                        variant="outline"
                        disabled={busy}
                        onClick={() => {
                          setEditingId(category.id);
                          setEditingName(category.name);
                        }}
                        aria-label={`Modifier ${category.name}`}
                      >
                        <Pencil className="size-3.5" />
                      </Button>
                      <Button
                        size="icon-sm"
                        variant="outline"
                        disabled={busy}
                        onClick={() =>
                          void run(() => setExpenseCategoryActive(category.id, !category.is_active), category.is_active ? "Catégorie désactivée." : "Catégorie réactivée.")
                        }
                        aria-label={category.is_active ? `Désactiver ${category.name}` : `Réactiver ${category.name}`}
                      >
                        <Power className="size-3.5" />
                      </Button>
                    </>
                  ) : null}
                </>
              )}
            </li>
          ))}
          {categories.length === 0 ? <li className="text-sm text-muted-foreground">Aucune catégorie.</li> : null}
        </ul>
      </DialogContent>
    </Dialog>
  );
}
