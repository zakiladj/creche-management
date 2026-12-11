/**
 * One-time Chart.js registration + shared, low-end-hardware-friendly
 * defaults for the Financial Analytics report (Phase 12.3) — the
 * project's only chart usage so far (`CLAUDE.md` rule 10: "do not add
 * large dependencies without a clear technical reason" — charts are
 * explicitly required this phase, and Chart.js is a canvas renderer,
 * not an SVG-DOM one, which repaints far more cheaply on the target
 * i3/4GB/mechanical-HDD hardware than a DOM-heavy alternative).
 *
 * Only the controllers/elements/scales/plugins this report's own two
 * chart types (line + bar) actually use are registered — never
 * `Chart.register(...registerables)` (that would pull in every
 * controller Chart.js ships, including ones this project never
 * renders, defeating the point of a "lightweight" chart choice).
 */
import { BarController, BarElement, CategoryScale, Chart, Legend, LinearScale, LineController, LineElement, PointElement, Tooltip } from "chart.js";

Chart.register(LineController, BarController, CategoryScale, LinearScale, PointElement, LineElement, BarElement, Legend, Tooltip);

/**
 * Shared base options for every chart in this report: animation is
 * explicitly disabled (`CLAUDE.md`'s own "no animation-heavy visuals"
 * performance rule for this phase), `maintainAspectRatio: false` (so
 * the chart fills its own fixed-height container instead of fighting
 * the page layout), and `responsive: true` (resizes on window resize,
 * not on a polling timer — no continuous redraw loop).
 */
export const BASE_CHART_OPTIONS = {
  responsive: true,
  maintainAspectRatio: false,
  animation: false as const,
  interaction: { mode: "index" as const, intersect: false },
};

/**
 * Reads a design-token CSS variable's *current, theme-resolved* color
 * (light or dark, whichever is active) directly off `<html>` — never a
 * hard-coded hex value (rule 23). Chart.js hands whatever string it is
 * given straight to the Canvas 2D context, which already understands
 * this project's `oklch(...)` token values natively.
 */
export function readColorToken(variableName: string, fallback: string): string {
  if (typeof document === "undefined") return fallback;
  const value = getComputedStyle(document.documentElement).getPropertyValue(variableName).trim();
  return value.length > 0 ? value : fallback;
}
