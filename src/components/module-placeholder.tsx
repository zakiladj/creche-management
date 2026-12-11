import { Construction } from "lucide-react";

export function ModulePlaceholder() {
  return (
    <div className="flex flex-col items-center justify-center gap-2 rounded-lg border border-dashed border-border bg-card/40 px-6 py-16 text-center">
      <Construction className="size-7 text-muted-foreground" />
      <p className="text-sm font-medium text-foreground">
        Module en préparation
      </p>
      <p className="text-sm text-muted-foreground">
        Cette fonctionnalité sera ajoutée prochainement.
      </p>
    </div>
  );
}
