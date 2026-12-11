import { Skeleton } from "@/components/ui/skeleton";

/**
 * `<Suspense>` fallback for lazy-loaded routes (Phase 15.1) — reuses
 * the existing generic `Skeleton` primitive (rule 26), never a new
 * loading-page design. A brief visible "Chargement..." label plus a
 * page-header-shaped skeleton keeps the layout stable (no height
 * jump once the real page mounts) without any animation beyond the
 * `Skeleton`'s own existing subtle pulse.
 */
export function RouteLoadingFallback() {
  return (
    <div className="flex flex-col gap-5">
      <div className="flex flex-col gap-1">
        <Skeleton className="h-6 w-48" />
        <span className="text-sm text-muted-foreground">Chargement...</span>
      </div>
      <Skeleton className="h-32 w-full" />
      <Skeleton className="h-32 w-full" />
    </div>
  );
}
