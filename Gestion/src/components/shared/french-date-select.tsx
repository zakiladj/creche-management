import { useEffect, useState } from "react";

import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

const FRENCH_MONTHS = [
  "Janvier",
  "Février",
  "Mars",
  "Avril",
  "Mai",
  "Juin",
  "Juillet",
  "Août",
  "Septembre",
  "Octobre",
  "Novembre",
  "Décembre",
];

interface ParsedIsoDate {
  day?: number;
  month?: number;
  year?: number;
}

function parseIsoDate(value: string): ParsedIsoDate {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
  if (!match) return {};
  const year = Number(match[1]);
  const month = Number(match[2]);
  const day = Number(match[3]);
  if (!year || !month || !day) return {};
  return { day, month, year };
}

/**
 * Number of days in `month` (1-12) for `year`. When `year` isn't chosen
 * yet, a leap year (2000) is used as a stand-in so 29 stays selectable for
 * February until a real year narrows it down — `commit` re-clamps once the
 * year is actually picked.
 */
function daysInMonth(year: number | undefined, month: number | undefined): number {
  if (!month) return 31;
  return new Date(year ?? 2000, month, 0).getDate();
}

function toIsoDate(day?: number, month?: number, year?: number): string {
  if (!day || !month || !year) return "";
  return `${year}-${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
}

interface FrenchDateSelectProps {
  /** ISO `YYYY-MM-DD`, or `""` while the selection is incomplete. */
  value: string;
  onChange: (value: string) => void;
  minYear: number;
  maxYear: number;
  disabled?: boolean;
  invalid?: boolean;
  /** Prefixes each internal `<Select>`'s `id` (e.g. `"date_of_birth"`). */
  idPrefix: string;
}

/**
 * A lightweight Day/Month/Year date picker — three plain `<Select>`s, no
 * calendar-grid dependency. Produces/consumes plain ISO `YYYY-MM-DD`
 * strings; the database format never changes, only how the user enters it.
 */
export function FrenchDateSelect({
  value,
  onChange,
  minYear,
  maxYear,
  disabled,
  invalid,
  idPrefix,
}: FrenchDateSelectProps) {
  const [day, setDay] = useState<number | undefined>(() => parseIsoDate(value).day);
  const [month, setMonth] = useState<number | undefined>(() => parseIsoDate(value).month);
  const [year, setYear] = useState<number | undefined>(() => parseIsoDate(value).year);

  // Re-syncs when the parent resets/prefills `value` from the outside.
  // `commit` below only calls `onChange` once day/month/year are all set,
  // so while the user is mid-selection `value` stays stable and this never
  // fights their in-progress choice.
  useEffect(() => {
    const parsed = parseIsoDate(value);
    setDay(parsed.day);
    setMonth(parsed.month);
    setYear(parsed.year);
  }, [value]);

  function commit(nextDay: number | undefined, nextMonth: number | undefined, nextYear: number | undefined) {
    setDay(nextDay);
    setMonth(nextMonth);
    setYear(nextYear);
    onChange(toIsoDate(nextDay, nextMonth, nextYear));
  }

  function handleDayChange(raw: string | null) {
    commit(raw ? Number(raw) : undefined, month, year);
  }

  function handleMonthChange(raw: string | null) {
    const nextMonth = raw ? Number(raw) : undefined;
    const maxDay = daysInMonth(year, nextMonth);
    commit(day && day > maxDay ? maxDay : day, nextMonth, year);
  }

  function handleYearChange(raw: string | null) {
    const nextYear = raw ? Number(raw) : undefined;
    const maxDay = daysInMonth(nextYear, month);
    commit(day && day > maxDay ? maxDay : day, month, nextYear);
  }

  const maxDay = daysInMonth(year, month);
  const dayOptions = Array.from({ length: maxDay }, (_, index) => index + 1);
  const yearOptions = Array.from({ length: maxYear - minYear + 1 }, (_, index) => maxYear - index);

  return (
    <div className="grid grid-cols-3 gap-2">
      <Select value={day ? String(day) : ""} onValueChange={handleDayChange} disabled={disabled}>
        <SelectTrigger
          id={`${idPrefix}-day`}
          className="w-full"
          aria-label="Jour"
          aria-invalid={invalid}
        >
          <SelectValue placeholder="Jour" />
        </SelectTrigger>
        <SelectContent>
          {dayOptions.map((option) => (
            <SelectItem key={option} value={String(option)}>
              {option}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>

      <Select value={month ? String(month) : ""} onValueChange={handleMonthChange} disabled={disabled}>
        <SelectTrigger
          id={`${idPrefix}-month`}
          className="w-full"
          aria-label="Mois"
          aria-invalid={invalid}
        >
          <SelectValue>
            {(raw: string) => FRENCH_MONTHS[Number(raw) - 1] ?? "Mois"}
          </SelectValue>
        </SelectTrigger>
        <SelectContent>
          {FRENCH_MONTHS.map((label, index) => (
            <SelectItem key={label} value={String(index + 1)}>
              {label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>

      <Select value={year ? String(year) : ""} onValueChange={handleYearChange} disabled={disabled}>
        <SelectTrigger
          id={`${idPrefix}-year`}
          className="w-full"
          aria-label="Année"
          aria-invalid={invalid}
        >
          <SelectValue placeholder="Année" />
        </SelectTrigger>
        <SelectContent>
          {yearOptions.map((option) => (
            <SelectItem key={option} value={String(option)}>
              {option}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}
