import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Loader2, Save } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";

import { DAY_TYPE_LABELS, SUBSCRIPTION_PLAN_STATUS_LABELS, SUBSCRIPTION_TYPE_LABELS } from "../lib/subscription-format";
import {
  subscriptionPlanFormDefaultValues,
  subscriptionPlanFormSchema,
  type SubscriptionPlanFormValues,
} from "../schemas/subscription-plan-schema";
import type { DayType, SubscriptionPlanStatus, SubscriptionType } from "../types/subscription";

interface SubscriptionPlanFormProps {
  onSubmit: (values: SubscriptionPlanFormValues) => void | Promise<void>;
  onCancel: () => void;
  submitting: boolean;
  /** Pre-fills the form for the Edit page; omitted (create) falls back to the empty defaults. */
  defaultValues?: Partial<SubscriptionPlanFormValues>;
}

interface FieldErrorProps {
  message?: string;
}

function FieldError({ message }: FieldErrorProps) {
  if (!message) return null;
  return (
    <p role="alert" className="text-xs text-destructive">
      {message}
    </p>
  );
}

/**
 * Reusable form for creating and editing a subscription plan (Phase
 * 10.4) — same shape as `ClassForm`/`EmployeeForm`: owns its own
 * validation (React Hook Form + Zod), the caller only supplies what
 * happens on submit/cancel and whether a submission is in flight, so
 * both `NewSubscriptionPlanPage` and `EditSubscriptionPlanPage` reuse
 * this unchanged (rule 50).
 */
export function SubscriptionPlanForm({ onSubmit, onCancel, submitting, defaultValues }: SubscriptionPlanFormProps) {
  const {
    register,
    handleSubmit,
    control,
    formState: { errors },
  } = useForm<SubscriptionPlanFormValues>({
    resolver: zodResolver(subscriptionPlanFormSchema),
    defaultValues: defaultValues ?? subscriptionPlanFormDefaultValues,
  });

  return (
    <form onSubmit={handleSubmit(onSubmit)} noValidate className="flex flex-col gap-5">
      <Card>
        <CardHeader>
          <CardTitle>Informations de l'abonnement</CardTitle>
        </CardHeader>
        <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <div className="flex flex-col gap-1.5 sm:col-span-2">
            <Label htmlFor="title">Titre abonnement *</Label>
            <Input
              id="title"
              placeholder="Ex. Abonnement Mensuel Standard"
              aria-invalid={!!errors.title}
              aria-describedby={errors.title ? "title-error" : undefined}
              {...register("title")}
            />
            <span id="title-error">
              <FieldError message={errors.title?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="subscription_type">Type abonnement *</Label>
            <Controller
              control={control}
              name="subscription_type"
              render={({ field }) => (
                <Select value={field.value ?? ""} onValueChange={field.onChange}>
                  <SelectTrigger
                    id="subscription_type"
                    className="w-full"
                    aria-invalid={!!errors.subscription_type}
                    aria-describedby={errors.subscription_type ? "subscription_type-error" : undefined}
                  >
                    <SelectValue placeholder="Sélectionner...">
                      {(raw: string) => (raw ? SUBSCRIPTION_TYPE_LABELS[raw as SubscriptionType] : "Sélectionner...")}
                    </SelectValue>
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="MONTHLY">{SUBSCRIPTION_TYPE_LABELS.MONTHLY}</SelectItem>
                    <SelectItem value="QUARTERLY">{SUBSCRIPTION_TYPE_LABELS.QUARTERLY}</SelectItem>
                    <SelectItem value="BIANNUAL">{SUBSCRIPTION_TYPE_LABELS.BIANNUAL}</SelectItem>
                    <SelectItem value="ANNUAL">{SUBSCRIPTION_TYPE_LABELS.ANNUAL}</SelectItem>
                    <SelectItem value="OTHER">{SUBSCRIPTION_TYPE_LABELS.OTHER}</SelectItem>
                  </SelectContent>
                </Select>
              )}
            />
            <span id="subscription_type-error">
              <FieldError message={errors.subscription_type?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="day_type">Type de journée *</Label>
            <Controller
              control={control}
              name="day_type"
              render={({ field }) => (
                <Select value={field.value ?? ""} onValueChange={field.onChange}>
                  <SelectTrigger
                    id="day_type"
                    className="w-full"
                    aria-invalid={!!errors.day_type}
                    aria-describedby={errors.day_type ? "day_type-error" : undefined}
                  >
                    <SelectValue placeholder="Sélectionner...">
                      {(raw: string) => (raw ? DAY_TYPE_LABELS[raw as DayType] : "Sélectionner...")}
                    </SelectValue>
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="HALF_DAY">{DAY_TYPE_LABELS.HALF_DAY}</SelectItem>
                    <SelectItem value="FULL_DAY">{DAY_TYPE_LABELS.FULL_DAY}</SelectItem>
                  </SelectContent>
                </Select>
              )}
            />
            <span id="day_type-error">
              <FieldError message={errors.day_type?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="duration_days">Durée en jours *</Label>
            <Input
              id="duration_days"
              type="number"
              min={1}
              inputMode="numeric"
              placeholder="Ex. 30"
              aria-invalid={!!errors.duration_days}
              aria-describedby={errors.duration_days ? "duration_days-error" : undefined}
              {...register("duration_days")}
            />
            <span id="duration_days-error">
              <FieldError message={errors.duration_days?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="price">Prix (DA) *</Label>
            <Input
              id="price"
              type="number"
              min={0}
              step="0.01"
              inputMode="decimal"
              placeholder="Ex. 8000"
              aria-invalid={!!errors.price}
              aria-describedby={errors.price ? "price-error" : undefined}
              {...register("price")}
            />
            <span id="price-error">
              <FieldError message={errors.price?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="status">Statut</Label>
            <Controller
              control={control}
              name="status"
              render={({ field }) => (
                <Select value={field.value} onValueChange={field.onChange}>
                  <SelectTrigger id="status" className="w-full">
                    <SelectValue>
                      {(raw: string) => SUBSCRIPTION_PLAN_STATUS_LABELS[raw as SubscriptionPlanStatus] ?? raw}
                    </SelectValue>
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="ACTIVE">{SUBSCRIPTION_PLAN_STATUS_LABELS.ACTIVE}</SelectItem>
                    <SelectItem value="INACTIVE">{SUBSCRIPTION_PLAN_STATUS_LABELS.INACTIVE}</SelectItem>
                  </SelectContent>
                </Select>
              )}
            />
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="registration_fee">Frais inscription</Label>
            <Input
              id="registration_fee"
              type="number"
              min={0}
              step="0.01"
              inputMode="decimal"
              placeholder="Ex. 2000"
              aria-invalid={!!errors.registration_fee}
              aria-describedby={errors.registration_fee ? "registration_fee-error" : undefined}
              {...register("registration_fee")}
            />
            <span id="registration_fee-error">
              <FieldError message={errors.registration_fee?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="books_fee">Frais livres</Label>
            <Input
              id="books_fee"
              type="number"
              min={0}
              step="0.01"
              inputMode="decimal"
              placeholder="Ex. 1500"
              aria-invalid={!!errors.books_fee}
              aria-describedby={errors.books_fee ? "books_fee-error" : undefined}
              {...register("books_fee")}
            />
            <span id="books_fee-error">
              <FieldError message={errors.books_fee?.message} />
            </span>
          </div>

          <div className="flex flex-col gap-1.5 sm:col-span-2">
            <Label htmlFor="description">Description</Label>
            <Textarea
              id="description"
              rows={3}
              aria-invalid={!!errors.description}
              aria-describedby={errors.description ? "description-error" : undefined}
              {...register("description")}
            />
            <span id="description-error">
              <FieldError message={errors.description?.message} />
            </span>
          </div>
        </CardContent>
      </Card>

      <div className="flex justify-end gap-2">
        <Button type="button" variant="outline" onClick={onCancel} disabled={submitting}>
          Annuler
        </Button>
        <Button type="submit" disabled={submitting}>
          {submitting ? <Loader2 className="size-4 animate-spin" /> : <Save className="size-4" />}
          Enregistrer
        </Button>
      </div>
    </form>
  );
}
