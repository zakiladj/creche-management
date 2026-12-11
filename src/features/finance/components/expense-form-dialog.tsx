import { useEffect, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Download, Eye, FileUp, Loader2, Paperclip, Save, Trash2 } from "lucide-react";
import { toast } from "sonner";

import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";

import {
  attachExpenseInvoice,
  createExpense,
  openExpenseInvoice,
  removeExpenseInvoice,
  saveExpenseInvoiceAs,
  selectInvoiceFile,
  updateExpense,
} from "../api/expenses-api";
import { toExpenseErrorMessage } from "../lib/expense-format";
import { PAYMENT_METHOD_LABELS } from "../lib/finance-format";
import { todayIsoDate } from "../lib/finance-format";
import { expenseFormSchema, parseAmountInput, type ExpenseFormValues } from "../schemas/expense-schema";
import type { Expense, ExpenseInput } from "../types/expense";
import type { FinancialCategory, PaymentMethod } from "../types/finance";

const NO_PAYMENT_METHOD = "NONE";
const PAYMENT_METHODS: PaymentMethod[] = ["CASH", "BANK_TRANSFER", "CARD", "OTHER"];

const CURRENT_YEAR = new Date().getFullYear();

function fileNameOf(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

function emptyValues(): ExpenseFormValues {
  return { expense_date: todayIsoDate(), category_id: "", label: "", amount: "", supplier: "", invoice_number: "", notes: "", payment_method: "" };
}

function valuesFromExpense(expense: Expense): ExpenseFormValues {
  return {
    expense_date: expense.expense_date,
    category_id: expense.category_id === null ? "" : String(expense.category_id),
    label: expense.label,
    amount: String(expense.amount),
    supplier: expense.supplier ?? "",
    invoice_number: expense.invoice_number ?? "",
    notes: expense.notes ?? "",
    payment_method: expense.payment_method ?? "",
  };
}

interface ExpenseFormDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** `null` creates a new charge; an `ACTIVE` expense edits it. */
  expense: Expense | null;
  categories: FinancialCategory[];
  /** Called after any successful mutation so the list re-fetches from SQLite (rule 54). */
  onChanged: () => void;
}

/**
 * Create / edit a charge ("Nouvelle charge" / "Modifier la charge") —
 * one shared dialog for both (rule 50). On create, an optional invoice
 * is picked first and attached right after the charge is saved; on
 * edit, the existing invoice can be viewed, downloaded, replaced or
 * removed immediately. Only active categories can be chosen, except an
 * edited charge keeps its own (possibly since-deactivated) category.
 */
export function ExpenseFormDialog({ open, onOpenChange, expense, categories, onChanged }: ExpenseFormDialogProps) {
  const isEdit = expense !== null;
  const [submitting, setSubmitting] = useState(false);
  const [invoiceBusy, setInvoiceBusy] = useState(false);
  const [pendingInvoicePath, setPendingInvoicePath] = useState<string | null>(null);
  const [current, setCurrent] = useState<Expense | null>(expense);

  const {
    register,
    control,
    handleSubmit,
    reset,
    formState: { errors },
  } = useForm<ExpenseFormValues>({ resolver: zodResolver(expenseFormSchema), defaultValues: emptyValues() });

  useEffect(() => {
    if (!open) return;
    setCurrent(expense);
    setPendingInvoicePath(null);
    reset(expense ? valuesFromExpense(expense) : emptyValues());
  }, [open, expense, reset]);

  const selectableCategories = categories.filter((category) => category.is_active || category.id === current?.category_id);

  async function onSubmit(values: ExpenseFormValues) {
    if (submitting) return;
    setSubmitting(true);
    try {
      const input: ExpenseInput = {
        category_id: Number(values.category_id),
        expense_date: values.expense_date,
        amount: parseAmountInput(values.amount),
        label: values.label.trim(),
        supplier: values.supplier?.trim() || null,
        invoice_number: values.invoice_number?.trim() || null,
        notes: values.notes?.trim() || null,
        payment_method: (values.payment_method || null) as PaymentMethod | null,
      };
      const saved = isEdit ? await updateExpense(expense.id, input) : await createExpense(input);

      if (!isEdit && pendingInvoicePath) {
        try {
          await attachExpenseInvoice(saved.id, pendingInvoicePath);
        } catch (err) {
          console.error("[finance] attach_expense_invoice_command failed:", err);
          toast.warning(`Charge enregistrée, mais la facture n'a pas pu être jointe : ${toExpenseErrorMessage(err, "fichier refusé.")}`);
          onChanged();
          onOpenChange(false);
          return;
        }
      }
      toast.success(isEdit ? "Charge modifiée avec succès." : "Charge enregistrée avec succès.");
      onChanged();
      onOpenChange(false);
    } catch (err) {
      console.error("[finance] save expense failed:", err);
      toast.error(toExpenseErrorMessage(err));
    } finally {
      setSubmitting(false);
    }
  }

  async function handlePickInvoice() {
    if (invoiceBusy) return;
    setInvoiceBusy(true);
    try {
      const picked = await selectInvoiceFile();
      if (picked === null) return;
      if (isEdit && current) {
        const updated = await attachExpenseInvoice(current.id, picked);
        setCurrent(updated);
        toast.success(current.has_attachment ? "Facture remplacée." : "Facture jointe.");
        onChanged();
      } else {
        setPendingInvoicePath(picked);
      }
    } catch (err) {
      console.error("[finance] invoice selection failed:", err);
      toast.error(toExpenseErrorMessage(err, "Impossible de joindre la facture."));
    } finally {
      setInvoiceBusy(false);
    }
  }

  async function runInvoiceAction(action: () => Promise<unknown>, failure: string) {
    if (invoiceBusy) return;
    setInvoiceBusy(true);
    try {
      await action();
    } catch (err) {
      console.error("[finance] invoice action failed:", err);
      toast.error(toExpenseErrorMessage(err, failure));
    } finally {
      setInvoiceBusy(false);
    }
  }

  async function handleRemoveInvoice() {
    if (!current) return;
    await runInvoiceAction(async () => {
      const updated = await removeExpenseInvoice(current.id);
      setCurrent(updated);
      toast.success("Facture supprimée.");
      onChanged();
    }, "Impossible de supprimer la facture.");
  }

  const attachmentName = isEdit ? current?.attachment_name : pendingInvoicePath ? fileNameOf(pendingInvoicePath) : null;

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{isEdit ? `Modifier la charge ${expense.reference}` : "Nouvelle charge"}</DialogTitle>
          <DialogDescription>Enregistrez une dépense de la crèche, avec sa facture si vous l'avez.</DialogDescription>
        </DialogHeader>

        <form id="expense-form" onSubmit={(event) => void handleSubmit(onSubmit)(event)} className="flex max-h-[60vh] flex-col gap-3 overflow-y-auto pr-1">
          <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="expense-date-day">Date</Label>
              <Controller
                control={control}
                name="expense_date"
                render={({ field }) => (
                  <FrenchDateSelect idPrefix="expense-date" value={field.value} onChange={field.onChange} minYear={CURRENT_YEAR - 5} maxYear={CURRENT_YEAR + 1} />
                )}
              />
              {errors.expense_date ? <p role="alert" className="text-xs text-destructive">{errors.expense_date.message}</p> : null}
            </div>

            <div className="flex flex-col gap-1.5">
              <Label htmlFor="expense-category">Catégorie</Label>
              <Controller
                control={control}
                name="category_id"
                render={({ field }) => (
                  <Select value={field.value} onValueChange={(value) => field.onChange(value ?? "")}>
                    <SelectTrigger id="expense-category" className="w-full" aria-invalid={Boolean(errors.category_id)}>
                      <SelectValue placeholder="Choisir une catégorie">
                        {(raw: string) => selectableCategories.find((category) => String(category.id) === raw)?.name ?? "Choisir une catégorie"}
                      </SelectValue>
                    </SelectTrigger>
                    <SelectContent>
                      {selectableCategories.map((category) => (
                        <SelectItem key={category.id} value={String(category.id)}>
                          {category.name}
                          {category.is_active ? "" : " (inactive)"}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                )}
              />
              {errors.category_id ? <p role="alert" className="text-xs text-destructive">{errors.category_id.message}</p> : null}
            </div>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="expense-label">Libellé</Label>
            <Input id="expense-label" {...register("label")} aria-invalid={Boolean(errors.label)} />
            {errors.label ? <p role="alert" className="text-xs text-destructive">{errors.label.message}</p> : null}
          </div>

          <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="expense-amount">Montant (DA)</Label>
              <Input id="expense-amount" inputMode="decimal" {...register("amount")} aria-invalid={Boolean(errors.amount)} />
              {errors.amount ? <p role="alert" className="text-xs text-destructive">{errors.amount.message}</p> : null}
            </div>
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="expense-invoice-number">N° de facture</Label>
              <Input id="expense-invoice-number" {...register("invoice_number")} aria-invalid={Boolean(errors.invoice_number)} />
              {errors.invoice_number ? <p role="alert" className="text-xs text-destructive">{errors.invoice_number.message}</p> : null}
            </div>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="expense-payment-method">Mode de paiement</Label>
            <Controller
              control={control}
              name="payment_method"
              render={({ field }) => (
                <Select value={field.value || NO_PAYMENT_METHOD} onValueChange={(value) => field.onChange(!value || value === NO_PAYMENT_METHOD ? "" : value)}>
                  <SelectTrigger id="expense-payment-method" className="w-full">
                    <SelectValue>
                      {(raw: string) => (raw === NO_PAYMENT_METHOD ? "Non précisé" : PAYMENT_METHOD_LABELS[raw as PaymentMethod] ?? "Non précisé")}
                    </SelectValue>
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value={NO_PAYMENT_METHOD}>Non précisé</SelectItem>
                    {PAYMENT_METHODS.map((method) => (
                      <SelectItem key={method} value={method}>
                        {PAYMENT_METHOD_LABELS[method]}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            />
            <p className="text-xs text-muted-foreground">Seul le paiement en espèces est décompté de la caisse.</p>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="expense-supplier">Fournisseur</Label>
            <Input id="expense-supplier" {...register("supplier")} aria-invalid={Boolean(errors.supplier)} />
            {errors.supplier ? <p role="alert" className="text-xs text-destructive">{errors.supplier.message}</p> : null}
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="expense-notes">Notes</Label>
            <Textarea id="expense-notes" rows={2} {...register("notes")} aria-invalid={Boolean(errors.notes)} />
            {errors.notes ? <p role="alert" className="text-xs text-destructive">{errors.notes.message}</p> : null}
          </div>

          <div className="flex flex-col gap-1.5 rounded-md border border-border p-3">
            <Label>Pièce jointe (facture)</Label>
            <p className="flex items-center gap-1.5 text-sm text-muted-foreground">
              <Paperclip className="size-3.5 shrink-0" />
              <span className="truncate">{attachmentName ?? "Aucune facture jointe"}</span>
            </p>
            <div className="flex flex-wrap gap-2">
              <Button type="button" variant="outline" size="sm" disabled={invoiceBusy} onClick={() => void handlePickInvoice()}>
                {invoiceBusy ? <Loader2 className="size-3.5 animate-spin" /> : <FileUp className="size-3.5" />}
                {attachmentName ? "Remplacer" : "Joindre une facture"}
              </Button>
              {isEdit && current?.has_attachment ? (
                <>
                  <Button type="button" variant="outline" size="sm" disabled={invoiceBusy} onClick={() => void runInvoiceAction(() => openExpenseInvoice(current.id), "La facture n'est plus disponible.")}>
                    <Eye className="size-3.5" />
                    Voir
                  </Button>
                  <Button type="button" variant="outline" size="sm" disabled={invoiceBusy} onClick={() => void runInvoiceAction(() => saveExpenseInvoiceAs(current.id), "Impossible d'enregistrer la facture.")}>
                    <Download className="size-3.5" />
                    Télécharger
                  </Button>
                  <Button type="button" variant="destructive" size="sm" disabled={invoiceBusy} onClick={() => void handleRemoveInvoice()}>
                    <Trash2 className="size-3.5" />
                    Supprimer
                  </Button>
                </>
              ) : null}
              {!isEdit && pendingInvoicePath ? (
                <Button type="button" variant="ghost" size="sm" onClick={() => setPendingInvoicePath(null)}>
                  Retirer
                </Button>
              ) : null}
            </div>
            <p className="text-xs text-muted-foreground">PDF, JPG ou PNG — 10 Mo maximum.</p>
          </div>
        </form>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)} disabled={submitting}>
            Annuler
          </Button>
          <Button type="submit" form="expense-form" disabled={submitting}>
            {submitting ? <Loader2 className="size-3.5 animate-spin" /> : <Save className="size-3.5" />}
            Enregistrer
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
