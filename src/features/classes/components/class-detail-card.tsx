import type { ReactNode } from "react";
import { Link } from "react-router";

import type { Employee } from "@/features/employees/types/employee";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

import type { ClassWithStats } from "../types/class";

function DetailField({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-xs font-medium text-muted-foreground">{label}</span>
      <span className="text-sm text-foreground">{value}</span>
    </div>
  );
}

interface ClassDetailCardProps {
  classItem: ClassWithStats;
  teacher: Employee | undefined;
}

/**
 * "Informations de la classe" section of the Class Profile — same
 * `DetailField` grid pattern already duplicated in `EmployeeDetailCard`/
 * `ParentDetailCard`. The responsible teacher's name links to their own
 * `/employees/:id` profile when resolved (reusing that existing route,
 * not a new one); falls back to "—" in the rare case described in
 * `ClassForm`'s own doc comment (a `teacher_id` that no longer resolves
 * to a current `TEACHER`-type employee).
 */
export function ClassDetailCard({ classItem, teacher }: ClassDetailCardProps) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>Informations de la classe</CardTitle>
      </CardHeader>
      <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <DetailField label="Nom" value={classItem.name} />
        <DetailField label="Niveau" value={classItem.level} />
        <DetailField
          label="Enseignant(e) responsable"
          value={
            teacher ? (
              <Button
                variant="link"
                className="h-auto p-0 text-sm"
                render={<Link to={`/employees/${teacher.id}`} />}
              >
                {teacher.first_name} {teacher.last_name}
              </Button>
            ) : (
              "—"
            )
          }
        />
        <DetailField label="Capacité" value={classItem.capacity} />
        <div className="sm:col-span-2">
          <DetailField label="Description" value={classItem.description ?? "—"} />
        </div>
      </CardContent>
    </Card>
  );
}
