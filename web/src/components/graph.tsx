import { useId } from "react";

import { SAMPLES } from "@/lib/history";
import { cn } from "@/lib/utils";

const HEIGHT = 100;
/** Kept free above and below, so that the line is never cut in half. */
const MARGIN = 4;

/** A smooth line through `points`: each bend is halfway between two samples. */
function curve(points: [number, number][]): string {
  const [first, ...rest] = points;
  if (!first) return "";
  let path = `M${first[0]},${first[1]}`;
  let [px, py] = first;
  for (const [x, y] of rest) {
    path += ` Q${px},${py} ${(px + x) / 2},${(py + y) / 2}`;
    [px, py] = [x, y];
  }
  return `${path} L${px},${py}`;
}

/**
 * The last three minutes as a line over a soft area, newest on the right.
 * What the panel has not measured yet stays empty.
 */
export function Trend({
  values,
  max,
  label,
  className,
}: {
  values: number[];
  max: number;
  label: string;
  className?: string;
}) {
  const fill = useId();
  const top = max > 0 ? max : 1;
  const offset = SAMPLES - values.length;
  const points = values.map((value, index): [number, number] => {
    const share = Math.min(1, Math.max(0, value / top));
    return [offset + index, HEIGHT - MARGIN - share * (HEIGHT - 2 * MARGIN)];
  });
  const line = curve(points);
  const right = SAMPLES - 1;

  return (
    <svg
      viewBox={`0 0 ${right} ${HEIGHT}`}
      preserveAspectRatio="none"
      role="img"
      aria-label={label}
      className={cn("h-16 w-full overflow-visible text-primary", className)}
    >
      <defs>
        <linearGradient id={fill} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="currentColor" stopOpacity={0.32} />
          <stop offset="1" stopColor="currentColor" stopOpacity={0} />
        </linearGradient>
      </defs>
      <line
        x1={0}
        x2={right}
        y1={HEIGHT}
        y2={HEIGHT}
        className="stroke-border"
        vectorEffect="non-scaling-stroke"
      />
      {points.length > 1 && (
        <>
          <path d={`${line} L${right},${HEIGHT} L${offset},${HEIGHT} Z`} fill={`url(#${fill})`} />
          <path
            d={line}
            fill="none"
            stroke="currentColor"
            strokeWidth={2}
            strokeLinecap="round"
            strokeLinejoin="round"
            vectorEffect="non-scaling-stroke"
          />
        </>
      )}
    </svg>
  );
}
