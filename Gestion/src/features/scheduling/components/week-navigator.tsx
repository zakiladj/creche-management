import { ChevronLeft, ChevronRight } from "lucide-react";

import { Button } from "@/components/ui/button";

import { formatWeekRangeFr, type WeekRange } from "../lib/schedule-format";

interface WeekNavigatorProps {
  week: WeekRange;
  onPrevious: () => void;
  onCurrent: () => void;
  onNext: () => void;
}

/** Previous/Current/Next week navigation + the selected week's own label — exactly this phase's own spec. Sunday→Saturday throughout — the Planning module's own canonical week convention (Reports keeps its own, separate Monday→Sunday convention, unaffected). */
export function WeekNavigator({ week, onPrevious, onCurrent, onNext }: WeekNavigatorProps) {
  return (
    <div className="flex flex-wrap items-center gap-3">
      <div className="flex items-center gap-1">
        <Button variant="outline" size="sm" aria-label="Semaine précédente" onClick={onPrevious}>
          <ChevronLeft className="size-3.5" />
          Précédente
        </Button>
        <Button variant="outline" size="sm" onClick={onCurrent}>
          Aujourd'hui
        </Button>
        <Button variant="outline" size="sm" aria-label="Semaine suivante" onClick={onNext}>
          Suivante
          <ChevronRight className="size-3.5" />
        </Button>
      </div>
      <span className="text-sm font-medium text-foreground">{formatWeekRangeFr(week)}</span>
    </div>
  );
}
