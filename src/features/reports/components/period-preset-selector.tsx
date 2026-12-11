import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";

import { PERIOD_PRESET_LABELS, type PeriodPreset } from "../lib/period-presets";

const PRESETS: PeriodPreset[] = [
  "TODAY",
  "YESTERDAY",
  "EXACT_DATE",
  "THIS_WEEK",
  "PREVIOUS_WEEK",
  "SELECTED_WEEK",
  "THIS_MONTH",
  "PREVIOUS_MONTH",
  "SELECTED_MONTH",
  "CUSTOM_RANGE",
];

const CURRENT_YEAR = new Date().getFullYear();

interface PeriodPresetSelectorProps {
  idPrefix: string;
  preset: PeriodPreset;
  onPresetChange: (preset: PeriodPreset) => void;
  selectedDate: string;
  onSelectedDateChange: (value: string) => void;
  customFrom: string;
  onCustomFromChange: (value: string) => void;
  customTo: string;
  onCustomToChange: (value: string) => void;
}

/**
 * Shared "Période" filter — the full preset button row required by
 * this phase (Aujourd'hui/Hier/Date précise/Cette semaine/Semaine
 * précédente/Semaine choisie/Ce mois/Mois précédent/Mois choisi/
 * Entre deux dates) plus whichever single extra control the active
 * preset needs (a date picker for "...choisie"/"...précise", a Du/Au
 * pair for "Entre deux dates"), reused unchanged by the Subscription,
 * Payment, and Financial report views so this filter bar never has
 * two slightly different implementations. "Entre deux dates" is the
 * same `CUSTOM_RANGE` preset `period-presets.ts` has always had — only
 * its visible French label changed, not its behavior.
 */
export function PeriodPresetSelector({
  idPrefix,
  preset,
  onPresetChange,
  selectedDate,
  onSelectedDateChange,
  customFrom,
  onCustomFromChange,
  customTo,
  onCustomToChange,
}: PeriodPresetSelectorProps) {
  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-center gap-2">
        {PRESETS.map((option) => (
          <Button key={option} variant={preset === option ? "default" : "outline"} size="sm" onClick={() => onPresetChange(option)}>
            {PERIOD_PRESET_LABELS[option]}
          </Button>
        ))}
      </div>

      {preset === "EXACT_DATE" || preset === "SELECTED_WEEK" || preset === "SELECTED_MONTH" ? (
        <div className="flex max-w-xs flex-col gap-1.5">
          <Label htmlFor={`${idPrefix}-selected-date-day`}>
            {preset === "EXACT_DATE" ? "Date" : preset === "SELECTED_WEEK" ? "Une date de la semaine" : "Une date du mois"}
          </Label>
          <FrenchDateSelect
            idPrefix={`${idPrefix}-selected-date`}
            value={selectedDate}
            onChange={onSelectedDateChange}
            minYear={CURRENT_YEAR - 5}
            maxYear={CURRENT_YEAR + 1}
          />
        </div>
      ) : null}

      {preset === "CUSTOM_RANGE" ? (
        <div className="flex flex-col gap-4 sm:flex-row sm:items-end">
          <div className="flex flex-1 flex-col gap-1.5">
            <Label htmlFor={`${idPrefix}-custom-from-day`}>Du</Label>
            <FrenchDateSelect
              idPrefix={`${idPrefix}-custom-from`}
              value={customFrom}
              onChange={onCustomFromChange}
              minYear={CURRENT_YEAR - 5}
              maxYear={CURRENT_YEAR + 1}
            />
          </div>
          <div className="flex flex-1 flex-col gap-1.5">
            <Label htmlFor={`${idPrefix}-custom-to-day`}>Au</Label>
            <FrenchDateSelect
              idPrefix={`${idPrefix}-custom-to`}
              value={customTo}
              onChange={onCustomToChange}
              minYear={CURRENT_YEAR - 5}
              maxYear={CURRENT_YEAR + 1}
            />
          </div>
        </div>
      ) : null}
    </div>
  );
}
