import { useId } from "react";

import { Tile } from "@/components/common";
import { PlayerHead } from "@/components/head/player-head";
import { Slider } from "@/components/ui/slider";
import { useI18n } from "@/lib/i18n";
import { cn } from "@/lib/utils";

/** The distances the game takes, in chunks. */
const LEAST = 2;
const MOST = 32;

const LOADS = [
  { name: "Light", advice: "Runs on nearly any machine." },
  { name: "Balanced", advice: "The game's usual range; fine for most servers." },
  { name: "Heavy", advice: "Needs a fast processor core and spare memory." },
  { name: "Extreme", advice: "Expect lag with more than a few players." },
];
/** Work above which the next level starts. */
const LIMITS = [350, 700, 1500];
const BARS = ["bg-ok", "bg-ok", "bg-warn", "bg-destructive"];

const area = (distance: number) => (2 * distance + 1) ** 2;

/** Sent chunks cost memory and traffic, active ones processor time, which runs out first. */
function loadOf(view: number, simulation: number): number {
  const work = area(view) * 0.35 + area(simulation);
  return LIMITS.filter((limit) => work > limit).length;
}

/** The value as the game would take it: not a number, or out of range, is not drawn as such. */
const clamp = (value: string) => Math.min(MOST, Math.max(LEAST, Math.trunc(Number(value)) || 10));

/** A chunk a square around one player: what is seen, and inside it what is alive. */
function ChunkMap({ view, simulation, name }: { view: number; simulation: number; name: string }) {
  const { t } = useI18n();
  const lines = useId();
  const cells = 2 * (Math.max(view, simulation, 8) + 1.5);
  const step = 100 / cells;
  const square = (chunks: number) => ({ width: `${chunks * step}%`, height: `${chunks * step}%` });
  const moves =
    "absolute top-1/2 left-1/2 -translate-1/2 transition-[width,height] duration-300 ease-out";
  return (
    <div
      data-gaze
      className="relative aspect-square w-full overflow-hidden rounded-2xl bg-console text-console-foreground"
    >
      <div
        style={square(2 * view + 1)}
        className={cn(moves, "rounded-[6%] bg-chart-2/15 ring-1 ring-chart-2/60")}
      />
      <div
        style={square(2 * simulation + 1)}
        className={cn(moves, "rounded-[4%] bg-primary/30 ring-1 ring-primary/70")}
      />
      <svg className="absolute inset-0 size-full text-console" aria-hidden>
        <defs>
          <pattern
            id={lines}
            x={`${50 - step / 2}%`}
            y={`${50 - step / 2}%`}
            width={`${step}%`}
            height={`${step}%`}
            patternUnits="userSpaceOnUse"
          >
            <path d="M0 0H100M0 0V100" stroke="currentColor" />
          </pattern>
        </defs>
        <rect width="100%" height="100%" fill={`url(#${lines})`} />
      </svg>
      <span className="absolute top-1/2 left-1/2 grid -translate-1/2">
        <PlayerHead name={name} />
      </span>
      <p className="absolute bottom-2.5 left-2.5 flex gap-3 rounded-lg bg-console/85 px-2.5 py-1 text-xs">
        <span className="flex items-center gap-1.5">
          <i className="size-2 rounded-[2px] bg-primary" />
          {t("Alive")}
        </span>
        <span className="flex items-center gap-1.5">
          <i className="size-2 rounded-[2px] bg-chart-2/60" />
          {t("Seen")}
        </span>
      </p>
    </div>
  );
}

function Distance({
  title,
  text,
  value,
  onChange,
}: {
  title: string;
  text: string;
  value: number;
  onChange: (value: string) => void;
}) {
  const { t, plural } = useI18n();
  const chunks = plural(value, "{count} chunk", "{count} chunks");
  return (
    <div className="grid gap-1.5">
      <div className="flex items-baseline justify-between gap-3">
        <h3 className="font-medium">{t(title)}</h3>
        <span className="text-lg font-bold tabular">{chunks}</span>
      </div>
      <Slider
        aria-label={t(title)}
        aria-valuetext={chunks}
        min={LEAST}
        max={MOST}
        value={[value]}
        onValueChange={([next]) => onChange(String(next))}
      />
      <p className="text-sm text-muted-foreground">{t(text)}</p>
    </div>
  );
}

export interface DistanceSetting {
  title: string;
  text: string;
  value: string;
  onChange: (value: string) => void;
}

/** How far players see and how far the world is alive, drawn around one player. */
export function Distances({
  view,
  simulation,
  slots,
  player,
  changed,
}: {
  view: DistanceSetting;
  simulation: DistanceSetting;
  slots: number;
  /** Whose head stands in the middle. */
  player: string;
  changed: boolean;
}) {
  const { t } = useI18n();
  const seen = clamp(view.value);
  const active = clamp(simulation.value);
  const load = loadOf(seen, active);
  return (
    <Tile
      className={cn(
        "grid gap-6 md:col-span-full md:grid-cols-[18rem_1fr]",
        changed && "ring-2 ring-primary ring-inset",
      )}
    >
      <ChunkMap view={seen} simulation={active} name={player} />
      <div className="grid content-between gap-5">
        <Distance {...view} value={seen} />
        <Distance {...simulation} value={active} />
        <div className="grid gap-2 rounded-xl bg-card p-4">
          <div className="flex items-center justify-between gap-3">
            <span className="font-medium">
              {t("Load")}: {t(LOADS[load]!.name)}
            </span>
            <span className="flex gap-1" aria-hidden>
              {LOADS.map((level, index) => (
                <i
                  key={level.name}
                  className={cn(
                    "h-1.5 w-7 rounded-full bg-muted transition-colors duration-300",
                    index <= load && BARS[load],
                  )}
                />
              ))}
            </span>
          </div>
          <p className="text-sm text-muted-foreground">{t(LOADS[load]!.advice)}</p>
          <p className="text-xs text-muted-foreground tabular">
            {t("{one} chunks a player, {all} with all {slots} apart", {
              one: area(seen),
              all: area(seen) * slots,
              slots,
            })}
          </p>
        </div>
      </div>
    </Tile>
  );
}
