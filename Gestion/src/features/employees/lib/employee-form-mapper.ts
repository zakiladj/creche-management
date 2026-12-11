import type { EmployeeFormValues } from "../schemas/employee-schema";
import type { CreateEmployeeInput, Employee, UpdateEmployeeInput } from "../types/employee";

/** "" -> undefined, so blank optional fields aren't sent as empty strings. */
function blankToUndefined(value: string | undefined): string | undefined {
  const trimmed = value?.trim();
  return trimmed ? trimmed : undefined;
}

/** "" -> undefined, a numeric string -> number — `salary` stays a plain string in the form (see employee-schema.ts's own note on this). */
function blankToNumber(value: string | undefined): number | undefined {
  const trimmed = value?.trim();
  if (!trimmed) return undefined;
  const parsed = Number(trimmed);
  return Number.isNaN(parsed) ? undefined : parsed;
}

/**
 * Maps validated form values to the shape both `create_employee` and
 * `update_employee` expect. The two Rust input structs are structurally
 * identical except `status` (optional on create, required on update —
 * the form always supplies one, so this satisfies both), same reasoning
 * as `toParentMutationInput` in the Parents feature.
 */
export function toEmployeeMutationInput(values: EmployeeFormValues): CreateEmployeeInput & UpdateEmployeeInput {
  return {
    first_name: values.first_name.trim(),
    last_name: values.last_name.trim(),
    phone: values.phone.trim(),
    secondary_phone: blankToUndefined(values.secondary_phone),
    email: blankToUndefined(values.email),
    address: blankToUndefined(values.address),
    employee_type: values.employee_type,
    status: values.status,
    barcode_code: blankToUndefined(values.barcode_code),
    salary: blankToNumber(values.salary),
    level: blankToUndefined(values.level),
    hire_date: blankToUndefined(values.hire_date),
  };
}

/** Maps a loaded `Employee` to the edit form's initial values (`null` -> `""`). */
export function toEmployeeFormValues(employee: Employee): Partial<EmployeeFormValues> {
  return {
    first_name: employee.first_name,
    last_name: employee.last_name,
    phone: employee.phone,
    secondary_phone: employee.secondary_phone ?? "",
    email: employee.email ?? "",
    address: employee.address ?? "",
    employee_type: employee.employee_type,
    status: employee.status,
    barcode_code: employee.barcode_code ?? "",
    salary: employee.salary != null ? String(employee.salary) : "",
    level: employee.level ?? "",
    hire_date: employee.hire_date ?? "",
  };
}
