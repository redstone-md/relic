import type { ReactNode } from "react";

import { useI18n } from "@/lib/i18n";
import { cn } from "@/lib/utils";

import { type ColorCode, FLAGS, type Flag, MOTD_COLORS, type Style } from "./motd";
import type { Align } from "./width";

const COLOR_NAMES: Record<ColorCode, string> = {
  "0": "Black",
  "1": "Dark blue",
  "2": "Dark green",
  "3": "Dark aqua",
  "4": "Dark red",
  "5": "Purple",
  "6": "Gold",
  "7": "Grey",
  "8": "Dark grey",
  "9": "Blue",
  a: "Green",
  b: "Aqua",
  c: "Red",
  d: "Pink",
  e: "Yellow",
  f: "White",
};

/** Each format is a letter that shows it. */
const FORMATS: Record<Flag, { name: string; letter: string; look: string }> = {
  bold: { name: "Bold", letter: "B", look: "font-extrabold" },
  italic: { name: "Italic", letter: "I", look: "italic font-serif" },
  underline: { name: "Underline", letter: "U", look: "underline underline-offset-2" },
  strike: { name: "Strikethrough", letter: "S", look: "line-through" },
  obfuscated: { name: "Flickering letters", letter: "k", look: "motd-run" },
};

/** Lengths of the three strokes, and where they start. */
const ALIGNS: Record<Align, { name: string; path: string }> = {
  left: { name: "Align left", path: "M2 4h12M2 8h7M2 12h10" },
  center: { name: "Align centre", path: "M2 4h12M4.5 8h7M3 12h10" },
  right: { name: "Align right", path: "M2 4h12M7 8h7M4 12h10" },
};

function Tool({
  label,
  pressed,
  onClick,
  children,
}: {
  label: string;
  pressed?: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      aria-pressed={pressed}
      onClick={onClick}
      className="grid size-8 cursor-pointer place-items-center rounded-lg text-sm text-muted-foreground outline-none transition-colors hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring aria-pressed:bg-accent aria-pressed:text-primary"
    >
      {children}
    </button>
  );
}

/** Colours, formats and alignment for the line with the caret. */
export function MotdToolbar({
  style,
  align,
  onColor,
  onFlag,
  onClear,
  onAlign,
  onCode,
}: {
  /** The style at the caret, which the pressed buttons show. */
  style: Style;
  align: Align;
  onColor: (color: ColorCode) => void;
  onFlag: (flag: Flag) => void;
  onClear: () => void;
  onAlign: (align: Align) => void;
  onCode: () => void;
}) {
  const { t } = useI18n();
  return (
    // Keeps the focus and the selection in the message while a button is pressed.
    <div
      role="toolbar"
      aria-label={t("Text style")}
      onMouseDown={(event) => event.preventDefault()}
      className="flex flex-wrap items-center justify-between gap-x-4 gap-y-3"
    >
      <div className="grid grid-cols-8 gap-1.5 sm:grid-cols-16">
        {(Object.entries(MOTD_COLORS) as [ColorCode, string][]).map(([code, color]) => (
          <button
            key={code}
            type="button"
            title={t(COLOR_NAMES[code])}
            aria-label={t(COLOR_NAMES[code])}
            aria-pressed={style.color === code}
            onClick={() => onColor(code)}
            style={{ backgroundColor: color }}
            className={cn(
              "size-7 cursor-pointer rounded-lg ring-1 ring-foreground/15 outline-none ring-inset transition-transform hover:scale-112 active:scale-95",
              "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring aria-pressed:outline-2 aria-pressed:outline-offset-2 aria-pressed:outline-foreground",
            )}
          />
        ))}
      </div>
      <div className="flex flex-wrap items-center gap-0.5">
        {(Object.keys(FLAGS) as Flag[]).map((flag) => {
          const { name, letter, look } = FORMATS[flag];
          return (
            <Tool key={flag} label={t(name)} pressed={style[flag]} onClick={() => onFlag(flag)}>
              <span className={look} data-obfuscated={flag === "obfuscated" ? "" : undefined}>
                {letter}
              </span>
            </Tool>
          );
        })}
        <Tool label={t("Reset style")} onClick={onClear}>
          <svg viewBox="0 0 16 16" className="size-4 fill-none stroke-current" strokeWidth={1.6}>
            <path d="M3 3h10M8 3 6.5 13M10.5 9.5l3.5 3.5M14 9.5 10.5 13" strokeLinecap="round" />
          </svg>
        </Tool>
        <span className="mx-1 h-5 w-px bg-border" aria-hidden />
        {(Object.keys(ALIGNS) as Align[]).map((side) => (
          <Tool
            key={side}
            label={t(ALIGNS[side].name)}
            pressed={align === side}
            onClick={() => onAlign(side)}
          >
            <svg viewBox="0 0 16 16" className="size-4 fill-none stroke-current" strokeWidth={1.6}>
              <path d={ALIGNS[side].path} strokeLinecap="round" />
            </svg>
          </Tool>
        ))}
        <span className="mx-1 h-5 w-px bg-border" aria-hidden />
        <Tool label={t("Show the codes")} onClick={onCode}>
          <span className="font-mono">§</span>
        </Tool>
      </div>
    </div>
  );
}
