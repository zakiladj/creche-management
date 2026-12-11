import type { SubscriptionPlanFormValues } from "../schemas/subscription-plan-schema";
import type {
  CreateSubscriptionPlanInput,
  SubscriptionPlan,
  UpdateSubscriptionPlanInput,
} from "../types/subscription";

/** "" -> undefined, so a blank optional field isn't sent as an empty string/number. */
function blankToUndefined(value: string | undefined): string | undefined {
  const trimmed = value?.trim();
  return trimmed ? trimmed : undefined;
}

function blankToUndefinedNumber(value: string | undefined): number | undefined {
  const trimmed = value?.trim();
  return trimmed ? Number(trimmed) : undefined;
}

/**
 * Maps validated form values to the shape both `create_subscription_plan`
 * and `update_subscription_plan` expect. The two Rust input structs are
 * structurally identical except `status` (optional on create, required
 * on update) — since the form always supplies a status, one mapper
 * satisfies both, same reasoning as `toClassMutationInput`.
 */
export function toSubscriptionPlanMutationInput(
  values: SubscriptionPlanFormValues,
): CreateSubscriptionPlanInput & UpdateSubscriptionPlanInput {
  return {
    title: values.title.trim(),
    subscription_type: values.subscription_type,
    duration_days: Number(values.duration_days),
    price: Number(values.price),
    registration_fee: blankToUndefinedNumber(values.registration_fee),
    books_fee: blankToUndefinedNumber(values.books_fee),
    description: blankToUndefined(values.description),
    status: values.status,
    day_type: values.day_type,
  };
}

/** Maps a loaded `SubscriptionPlan` to the edit form's initial values (`null` -> `""`, numbers -> strings). */
export function toSubscriptionPlanFormValues(plan: SubscriptionPlan): Partial<SubscriptionPlanFormValues> {
  return {
    title: plan.title,
    subscription_type: plan.subscription_type,
    duration_days: String(plan.duration_days),
    price: String(plan.price),
    registration_fee: plan.registration_fee !== null ? String(plan.registration_fee) : "",
    books_fee: plan.books_fee !== null ? String(plan.books_fee) : "",
    description: plan.description ?? "",
    status: plan.status,
    day_type: plan.day_type,
  };
}
