import type { ReactNode } from "react";

import { Tile, TileLabel } from "@/components/common";
import { Trend } from "@/components/graph";
import type { IconName } from "@/components/icon";
import { useI18n } from "@/lib/i18n";
import { cn } from "@/lib/utils";

/** A figure with its last three minutes running along the foot of the tile. */
export function Reading({
  icon,
  label,
  value,
  note,
  values,
  max,
  className,
}: {
  icon: IconName;
  label: string;
  value: string;
  note?: ReactNode;
  values: number[];
  max: number;
  className?: string;
}) {
  const { t } = useI18n();
  return (
    <Tile className={cn("overflow-hidden px-5 pt-5 pb-0", className)} data-gaze>
      <TileLabel icon={icon}>{label}</TileLabel>
      <div className="mt-1 flex flex-wrap items-baseline justify-between gap-x-3">
        <p className="shrink-0 text-2xl leading-9 font-extrabold tracking-tight tabular sm:text-3xl">
          {value}
        </p>
        {note && <div className="truncate text-xs text-muted-foreground tabular">{note}</div>}
      </div>
      <Trend
        values={values}
        max={max}
        label={t("{label}, last three minutes", { label })}
        className="-mx-5 mt-auto h-10 w-auto pt-2 sm:h-16"
      />
    </Tile>
  );
}
