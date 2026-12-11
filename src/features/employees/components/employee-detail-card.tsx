import type { ReactNode } from "react";

import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

import type { Employee } from "../types/employee";

function DetailField({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-xs font-medium text-muted-foreground">{label}</span>
      <span className="text-sm text-foreground">{value}</span>
    </div>
  );
}

interface EmployeeDetailCardProps {
  employee: Employee;
}

/**
 * "Informations personnelles" section of the Employee Profile (Phase
 * 10.1.1 — the professional/employment/documents sections live in
 * `EmployeeDetailPage` itself, matching `ParentDetailPage`'s own
 * "one extracted card + inline additional sections" shape). Same
 * `DetailField` grid pattern already duplicated in `ParentDetailCard`
 * (and, before that, inline in `ChildDetailPage`). Nullable optional
 * fields fall back to "—", matching `EmployeesTable`'s own
 * null-handling for `email`.
 */
export function EmployeeDetailCard({ employee }: EmployeeDetailCardProps) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>Informations personnelles</CardTitle>
      </CardHeader>
      <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <DetailField label="Prénom" value={employee.first_name} />
        <DetailField label="Nom" value={employee.last_name} />
        <DetailField label="Téléphone" value={employee.phone} />
        <DetailField label="Téléphone secondaire" value={employee.secondary_phone ?? "—"} />
        <DetailField label="Email" value={employee.email ?? "—"} />
        <div className="sm:col-span-2">
          <DetailField label="Adresse" value={employee.address ?? "—"} />
        </div>
      </CardContent>
    </Card>
  );
}
