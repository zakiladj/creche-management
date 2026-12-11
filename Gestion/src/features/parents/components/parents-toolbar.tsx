import { Search } from "lucide-react";

import { Input } from "@/components/ui/input";

interface ParentsToolbarProps {
  search: string;
  onSearchChange: (value: string) => void;
}

/**
 * Search-only toolbar — unlike `ChildrenToolbar`, there is no status
 * filter here: `parents` has no status/lifecycle column (see Known Issue
 * #5 in PROJECT_STATUS.md), so there is nothing to filter by yet.
 */
export function ParentsToolbar({ search, onSearchChange }: ParentsToolbarProps) {
  return (
    <div className="relative w-full sm:max-w-sm">
      <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
      <Input
        value={search}
        onChange={(event) => onSearchChange(event.target.value)}
        placeholder="Rechercher par nom ou téléphone..."
        className="pl-8"
        aria-label="Rechercher un parent"
      />
    </div>
  );
}
