import { Search } from "lucide-react";

import { Input } from "@/components/ui/input";

interface ClassesToolbarProps {
  search: string;
  onSearchChange: (value: string) => void;
}

/** Search-only toolbar — mirrors `EmployeesToolbar`'s search box. No filter dropdowns: this phase's own UI spec names no class-list filters. */
export function ClassesToolbar({ search, onSearchChange }: ClassesToolbarProps) {
  return (
    <div className="relative w-full sm:max-w-sm">
      <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
      <Input
        value={search}
        onChange={(event) => onSearchChange(event.target.value)}
        placeholder="Rechercher par nom ou niveau..."
        className="pl-8"
        aria-label="Rechercher une classe"
      />
    </div>
  );
}
