import { useState } from "react";
import { Search } from "lucide-react";

import { Input } from "@/components/ui/input";

import type { Child } from "@/features/children/types/child";

import { useChildSearch } from "../hooks/use-child-search";
import { useDebouncedValue } from "../hooks/use-debounced-value";

const DEBOUNCE_MS = 300;

interface ChildSearchSelectProps {
  onSelect: (child: Child) => void;
}

/**
 * Search-as-you-type child picker for the Child Attendance Report —
 * a plain text input plus a small results list, not a new UI
 * primitive. Database-side search throughout (rule 44, via
 * `useChildSearch` -> `listChildren`'s own `search` param) — never a
 * client-side filter over the full children table.
 */
export function ChildSearchSelect({ onSelect }: ChildSearchSelectProps) {
  const [search, setSearch] = useState("");
  const debouncedSearch = useDebouncedValue(search, DEBOUNCE_MS);
  const { results, loading } = useChildSearch(debouncedSearch);

  function handleSelect(child: Child) {
    onSelect(child);
    setSearch("");
  }

  return (
    <div className="flex flex-col gap-2">
      <div className="relative">
        <Search className="pointer-events-none absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
        <Input
          value={search}
          onChange={(event) => setSearch(event.target.value)}
          placeholder="Rechercher un enfant par nom ou numéro d'inscription…"
          className="pl-8"
          aria-label="Rechercher un enfant"
        />
      </div>

      {search.trim() !== "" ? (
        <div className="max-h-56 overflow-auto rounded-md border border-border">
          {loading ? (
            <p className="px-3 py-2 text-sm text-muted-foreground">Recherche…</p>
          ) : results.length === 0 ? (
            <p className="px-3 py-2 text-sm text-muted-foreground">Aucun enfant trouvé.</p>
          ) : (
            <ul>
              {results.map((child) => (
                <li key={child.id}>
                  <button
                    type="button"
                    onClick={() => handleSelect(child)}
                    className="flex w-full flex-col items-start gap-0.5 px-3 py-2 text-left text-sm hover:bg-accent"
                  >
                    <span className="font-medium text-foreground">
                      {child.first_name} {child.last_name}
                    </span>
                    <span className="text-xs text-muted-foreground">{child.registration_number}</span>
                  </button>
                </li>
              ))}
            </ul>
          )}
        </div>
      ) : null}
    </div>
  );
}
