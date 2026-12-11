import type { ReactNode } from "react";

import { Building2 } from "lucide-react";

import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

import type { CrecheSettings } from "../types/creche-settings";

function DetailField({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-xs font-medium text-muted-foreground">{label}</span>
      <span className="text-sm text-foreground">{value}</span>
    </div>
  );
}

interface CrecheSettingsDetailCardProps {
  settings: CrecheSettings;
  logoUrl: string | null;
}

/**
 * Read-only "Crèche Information" view (Phase 10.5) — the Settings
 * page's default state, showing every field this phase's own spec
 * named. Same `DetailField` grid pattern already duplicated in
 * `ClassDetailCard`/`EmployeeDetailCard`/`SubscriptionPlanDetailCard`.
 */
export function CrecheSettingsDetailCard({ settings, logoUrl }: CrecheSettingsDetailCardProps) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>Informations de la crèche</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-5">
        <div className="flex items-center gap-4">
          <Avatar size="lg" className="size-16">
            {logoUrl ? <AvatarImage src={logoUrl} alt="" /> : null}
            <AvatarFallback>
              <Building2 className="size-6 text-muted-foreground" />
            </AvatarFallback>
          </Avatar>
          <span className="text-lg font-semibold text-foreground">{settings.name}</span>
        </div>

        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <DetailField label="Adresse" value={settings.address ?? "—"} />
          <DetailField label="Téléphone" value={settings.phone ?? "—"} />
          <DetailField label="Téléphone secondaire" value={settings.secondary_phone ?? "—"} />
          <DetailField label="Email" value={settings.email ?? "—"} />
          <DetailField label="N° registre" value={settings.registration_number ?? "—"} />
          <DetailField label="Nom responsable" value={settings.director_name ?? "—"} />
          <div className="sm:col-span-2">
            <DetailField label="Description" value={settings.description ?? "—"} />
          </div>
        </div>
      </CardContent>
    </Card>
  );
}
