import type { ReactNode } from "react";

import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

import type { Parent } from "../types/parent";

function DetailField({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-xs font-medium text-muted-foreground">{label}</span>
      <span className="text-sm text-foreground">{value}</span>
    </div>
  );
}

interface ParentDetailCardProps {
  parent: Parent;
}

/**
 * "Informations du parent" section of the Parent Profile — same
 * `DetailField` grid pattern already used inline in `ChildDetailPage`
 * (duplicated here rather than imported: it is a private, unexported
 * helper there, and the Children feature is off-limits to modify).
 * Nullable optional fields fall back to "—", matching `ParentsTable`'s
 * own null-handling for `email`/`profession`.
 */
export function ParentDetailCard({ parent }: ParentDetailCardProps) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>Informations du parent</CardTitle>
      </CardHeader>
      <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <DetailField label="Prénom" value={parent.first_name} />
        <DetailField label="Nom" value={parent.last_name} />
        <DetailField label="Téléphone" value={parent.phone} />
        <DetailField label="Téléphone secondaire" value={parent.secondary_phone ?? "—"} />
        <DetailField label="Email" value={parent.email ?? "—"} />
        <DetailField label="Profession" value={parent.profession ?? "—"} />
        <div className="sm:col-span-2">
          <DetailField label="Adresse" value={parent.address ?? "—"} />
        </div>
      </CardContent>
    </Card>
  );
}
