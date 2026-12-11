import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

import type {
  CreateEmployeeInput,
  Employee,
  EmployeesListParams,
  PagedResult,
  UpdateEmployeeInput,
} from "../types/employee";

const PHOTO_EXTENSIONS = ["jpg", "jpeg", "png", "webp"];
const PDF_EXTENSIONS = ["pdf"];

/**
 * Centralized Tauri bridge for the Employees feature. UI components must
 * never call `invoke()` directly — they go through functions here
 * instead, so the IPC contract (command name, argument shape) lives in
 * one place. Mirrors `parents-api.ts`/`children-api.ts` exactly.
 */
export function listEmployees(params: EmployeesListParams): Promise<PagedResult<Employee>> {
  return invoke<PagedResult<Employee>>("list_employees_command", { input: params });
}

export function createEmployee(input: CreateEmployeeInput): Promise<Employee> {
  return invoke<Employee>("create_employee_command", { input });
}

/** Fetches a single employee by id. Rejects with `{ kind: "NotFound", ... }` if it does not exist. */
export function getEmployeeById(id: number): Promise<Employee> {
  return invoke<Employee>("get_employee_by_id_command", { employeeId: id });
}

export function updateEmployee(id: number, input: UpdateEmployeeInput): Promise<Employee> {
  return invoke<Employee>("update_employee_command", { id, input });
}

export function deleteEmployee(id: number): Promise<void> {
  return invoke<void>("delete_employee_command", { id });
}

/**
 * Opens the native OS file picker restricted to supported image
 * formats — mirrors `selectPhotoFile` in `children-api.ts` (Children's
 * own file picker is off-limits to import from, so this is a deliberate
 * duplicate, same tradeoff as `use-debounced-value.ts`). Returns the
 * picked absolute path, or `null` if cancelled.
 */
export async function selectEmployeePhotoFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    filters: [{ name: "Images", extensions: PHOTO_EXTENSIONS }],
  });
  return typeof selected === "string" ? selected : null;
}

/**
 * Asks the backend to decode/resize the picked source image and return
 * a small ephemeral base64 `data:` URL for preview only. Calls the
 * *existing*, already-generic `read_image_preview` command
 * (`photo_commands.rs`) directly — it never touches `child_id` or any
 * Children-module code, so no new backend command was needed for this
 * half of the employee photo flow.
 */
export function readEmployeeImagePreview(sourcePath: string): Promise<string> {
  return invoke<string>("read_image_preview", { sourcePath });
}

/** Attaches a photo to an already-created employee — the backend controls the final storage path entirely. */
export function importEmployeePhoto(employeeId: number, sourcePath: string): Promise<Employee> {
  return invoke<Employee>("import_employee_photo_command", { employeeId, sourcePath });
}

/** Returns the already-saved profile photo for an employee as a base64 `data:` URL, or `null` if that employee has no photo. Employee-scoped only. */
export function getEmployeePhotoPreview(employeeId: number): Promise<string | null> {
  return invoke<string | null>("get_employee_photo_preview_command", { employeeId });
}

/**
 * Opens the native OS file picker restricted to PDF files — mirrors
 * `selectPdfFile` in `children-api.ts` (same deliberate-duplicate
 * reasoning as `selectEmployeePhotoFile` above). Used for both
 * `identity_document` and `diploma`.
 */
export async function selectEmployeePdfFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    filters: [{ name: "PDF", extensions: PDF_EXTENSIONS }],
  });
  return typeof selected === "string" ? selected : null;
}

/** Attaches an identity document PDF to an already-created employee. */
export function importEmployeeIdentityDocument(employeeId: number, sourcePath: string): Promise<Employee> {
  return invoke<Employee>("import_employee_identity_document_command", { employeeId, sourcePath });
}

/** Attaches a diploma PDF to an already-created employee. */
export function importEmployeeDiploma(employeeId: number, sourcePath: string): Promise<Employee> {
  return invoke<Employee>("import_employee_diploma_command", { employeeId, sourcePath });
}

/** Opens an employee's saved identity document with the OS's default PDF viewer. Employee-scoped only — the frontend never supplies a path. */
export function openEmployeeIdentityDocument(employeeId: number): Promise<void> {
  return invoke<void>("open_employee_identity_document_command", { employeeId });
}

/** Opens an employee's saved diploma with the OS's default PDF viewer. Employee-scoped only. */
export function openEmployeeDiploma(employeeId: number): Promise<void> {
  return invoke<void>("open_employee_diploma_command", { employeeId });
}
