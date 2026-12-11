import { Search } from "lucide-react";

import { Input } from "@/components/ui/input";

interface SubscriptionPlansToolbarProps {
  search: string;
  onSearchChange: (value: string) => void;
}

/** Search-only toolbar — mirrors `ClassesToolbar`'s search box. No filter dropdowns: this phase's own UI spec names no plan-list filters beyond the columns themselves. */
export function SubscriptionPlansToolbar({ search, onSearchChange }: SubscriptionPlansToolbarProps) {
  return (
    <div className="relative w-full sm:max-w-sm">
      <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
      <Input
        value={search}
        onChange={(event) => onSearchChange(event.target.value)}
        placeholder="Rechercher par titre..."
        className="pl-8"
        aria-label="Rechercher un abonnement"
      />
    </div>
  );
}
