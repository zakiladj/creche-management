import { useEffect, useState } from "react";

import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

interface ParsedTime {
  hour?: number;
  minute?: number;
}

function parseHhMm(value: string): ParsedTime {
  const match = /^(\d{2}):(\d{2})$/.exec(value);
  if (!match) return {};
  const hour = Number(match[1]);
  const minute = Number(match[2]);
  if (hour > 23 || minute > 59) return {};
  return { hour, minute };
}

function toHhMm(hour?: number, minute?: number): string {
  if (hour === undefined || minute === undefined) return "";
  return `${String(hour).padStart(2, "0")}:${String(minute).padStart(2, "0")}`;
}

const HOUR_OPTIONS = Array.from({ length: 24 }, (_, index) => index);
const MINUTE_OPTIONS = Array.from({ length: 60 }, (_, index) => index);

interface FrenchTimeSelectProps {
  /** Zero-padded 24-hour `HH:MM`, or `""` while the selection is incomplete. */
  value: string;
  onChange: (value: string) => void;
  disabled?: boolean;
  invalid?: boolean;
  /** Prefixes each internal `<Select>`'s `id` (e.g. `"schedule-start-time"`). */
  idPrefix: string;
}

/**
 * A lightweight Heure/Minute time-of-day picker — two plain
 * `<Select>`s, no calendar/clock-widget dependency, cloning
 * `FrenchDateSelect`'s own "N plain `<Select>`s, produces/consumes a
 * single plain string" architecture (this project's first
 * user-entered time-of-day value — see migration 0014's own doc
 * comment). Produces/consumes zero-padded 24-hour `HH:MM` strings,
 * exactly what `schedule_entry_service.rs::parse_time_hhmm` expects
 * and what the conflict query compares as plain text.
 */
export function FrenchTimeSelect({ value, onChange, disabled, invalid, idPrefix }: FrenchTimeSelectProps) {
  const [hour, setHour] = useState<number | undefined>(() => parseHhMm(value).hour);
  const [minute, setMinute] = useState<number | undefined>(() => parseHhMm(value).minute);

  // Re-syncs when the parent resets/prefills `value` from the outside —
  // same reasoning as `FrenchDateSelect`'s own effect.
  useEffect(() => {
    const parsed = parseHhMm(value);
    setHour(parsed.hour);
    setMinute(parsed.minute);
  }, [value]);

  function commit(nextHour: number | undefined, nextMinute: number | undefined) {
    setHour(nextHour);
    setMinute(nextMinute);
    onChange(toHhMm(nextHour, nextMinute));
  }

  function handleHourChange(raw: string | null) {
    commit(raw ? Number(raw) : undefined, minute);
  }

  function handleMinuteChange(raw: string | null) {
    commit(hour, raw ? Number(raw) : undefined);
  }

  return (
    <div className="grid grid-cols-2 gap-2">
      <Select value={hour !== undefined ? String(hour) : ""} onValueChange={handleHourChange} disabled={disabled}>
        <SelectTrigger id={`${idPrefix}-hour`} className="w-full" aria-label="Heure" aria-invalid={invalid}>
          <SelectValue placeholder="Heure" />
        </SelectTrigger>
        <SelectContent>
          {HOUR_OPTIONS.map((option) => (
            <SelectItem key={option} value={String(option)}>
              {String(option).padStart(2, "0")}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>

      <Select value={minute !== undefined ? String(minute) : ""} onValueChange={handleMinuteChange} disabled={disabled}>
        <SelectTrigger id={`${idPrefix}-minute`} className="w-full" aria-label="Minute" aria-invalid={invalid}>
          <SelectValue placeholder="Minute" />
        </SelectTrigger>
        <SelectContent>
          {MINUTE_OPTIONS.map((option) => (
            <SelectItem key={option} value={String(option)}>
              {String(option).padStart(2, "0")}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}
