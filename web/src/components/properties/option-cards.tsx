import { useId } from "react";

import { useI18n } from "@/lib/i18n";
import { cn } from "@/lib/utils";

import { isPicture, PixelArt } from "./pixel-art";

/** What a choice means for the people playing. */
const HINTS: Record<string, string> = {
  peaceful: "No monsters, no hunger",
  easy: "Monsters hit softly",
  normal: "As the game is meant to be",
  hard: "Hunger can kill",
  survival: "Gather, craft, stay alive",
  creative: "Every block, no damage",
  adventure: "For maps: blocks do not break",
  spectator: "Fly and watch",
};

/** A choice as cards with pictures. An unknown value gets a card of its own, so it is never lost. */
export function OptionCards({
  label,
  options,
  value,
  onChange,
}: {
  label: string;
  options: { value: string; label: string }[];
  value: string;
  onChange: (value: string) => void;
}) {
  const { t } = useI18n();
  const name = useId();
  const known = options.some((option) => option.value === value);
  const cards = known ? options : [...options, { value, label: value }];
  return (
    <fieldset aria-label={label} className="grid grid-cols-2 gap-2 xl:grid-cols-4">
      {cards.map((option) => (
        <label
          key={option.value}
          className={cn(
            "group flex min-w-0 cursor-pointer items-center gap-3 rounded-xl border p-3 transition-[background-color,border-color,scale] hover:border-foreground/25 active:scale-[0.98]",
            "has-checked:border-primary has-checked:bg-primary/12 has-focus-visible:ring-3 has-focus-visible:ring-ring/50",
          )}
        >
          <input
            type="radio"
            name={name}
            value={option.value}
            checked={option.value === value}
            onChange={() => onChange(option.value)}
            className="peer sr-only"
          />
          {isPicture(option.value) && (
            <PixelArt
              name={option.value}
              className="size-10 shrink-0 opacity-60 grayscale-70 transition-[filter,opacity,transform] duration-300 group-hover:-translate-y-0.5 group-hover:opacity-100 peer-checked:scale-108 peer-checked:opacity-100 peer-checked:grayscale-0"
            />
          )}
          <span className="min-w-0">
            <span className="block truncate text-sm font-medium">{t(option.label)}</span>
            {HINTS[option.value] && (
              <span className="block text-xs leading-snug text-muted-foreground">
                {t(HINTS[option.value]!)}
              </span>
            )}
          </span>
        </label>
      ))}
    </fieldset>
  );
}
