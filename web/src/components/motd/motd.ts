import { type Align, LINE_WIDTH, SPACE, widthOf } from "./width.ts";

/** The 16 colours of Minecraft formatting codes, as the client draws them; data of the game, not theme colours. */
export const MOTD_COLORS = {
  "0": "#000000",
  "1": "#0000AA",
  "2": "#00AA00",
  "3": "#00AAAA",
  "4": "#AA0000",
  "5": "#AA00AA",
  "6": "#FFAA00",
  "7": "#AAAAAA",
  "8": "#555555",
  "9": "#5555FF",
  a: "#55FF55",
  b: "#55FFFF",
  c: "#FF5555",
  d: "#FF55FF",
  e: "#FFFF55",
  f: "#FFFFFF",
} as const;

export type ColorCode = keyof typeof MOTD_COLORS;

/** What the server list draws text without a colour code in. */
export const PLAIN_COLOR = "#808080";

/** The formatting codes besides colours. */
export const FLAGS = {
  bold: "l",
  italic: "o",
  underline: "n",
  strike: "m",
  obfuscated: "k",
} as const;
export type Flag = keyof typeof FLAGS;

export interface Style extends Record<Flag, boolean> {
  /** A colour code, `#rrggbb` for the `§x` form some server programs read, or `null` for the list's own grey. */
  color: ColorCode | `#${string}` | null;
}

export const PLAIN: Style = {
  color: null,
  bold: false,
  italic: false,
  underline: false,
  strike: false,
  obfuscated: false,
};

/** Neighbouring characters of one style. */
export interface Run {
  text: string;
  style: Style;
}

const FLAG_NAMES = Object.keys(FLAGS) as Flag[];

export const isColorCode = (code: string): code is ColorCode => code in MOTD_COLORS;
export const sameStyle = (a: Style, b: Style) =>
  a.color === b.color && FLAG_NAMES.every((flag) => a[flag] === b[flag]);
export const hexOf = ({ color }: Style) =>
  color === null ? PLAIN_COLOR : isColorCode(color) ? MOTD_COLORS[color] : color;

/** How a style looks in the panel; obfuscated text also flickers, by `motd-run`. */
export const cssOf = (style: Style) => ({
  color: hexOf(style),
  fontWeight: style.bold ? "800" : "",
  fontStyle: style.italic ? "italic" : "",
  textDecorationLine: [style.underline && "underline", style.strike && "line-through"]
    .filter(Boolean)
    .join(" "),
});

/** Joins runs of one style and drops empty ones, so equal texts have equal runs. */
export function tidy(runs: readonly Run[]): Run[] {
  const result: Run[] = [];
  for (const run of runs) {
    const last = result.at(-1);
    if (!run.text) continue;
    if (last && sameStyle(last.style, run.style)) last.text += run.text;
    else result.push({ ...run });
  }
  return result;
}

const HEX = /^§x((?:§[0-9a-f]){6})/i;

/** Reads `§` codes. A colour ends the formatting before it, as in the game; `start` is the style that goes on
 * from the line before. */
export function readRuns(text: string, start: Style = PLAIN): { runs: Run[]; end: Style } {
  const runs: Run[] = [];
  let style = start;
  for (let index = 0; index < text.length; index++) {
    const code = text[index] === "§" ? text[index + 1]?.toLowerCase() : undefined;
    if (code === undefined) {
      runs.push({ text: text[index], style });
      continue;
    }
    const hex = HEX.exec(text.slice(index, index + 14));
    if (hex) {
      style = { ...PLAIN, color: `#${hex[1].replaceAll("§", "").toLowerCase()}` };
      index += 13;
      continue;
    }
    index++;
    if (isColorCode(code)) style = { ...PLAIN, color: code };
    else if (code === "r") style = PLAIN;
    else
      for (const flag of FLAG_NAMES) if (FLAGS[flag] === code) style = { ...style, [flag]: true };
  }
  return { runs: tidy(runs), end: style };
}

/** The codes that turn text of style `from` into `to`: as few as the game's rules allow. */
function codesBetween(from: Style, to: Style): string {
  const added = FLAG_NAMES.filter((flag) => to[flag] && !from[flag]);
  const ended = FLAG_NAMES.some((flag) => from[flag] && !to[flag]);
  if (from.color === to.color && !ended) return added.map((flag) => `§${FLAGS[flag]}`).join("");
  const color =
    to.color === null
      ? "§r"
      : isColorCode(to.color)
        ? `§${to.color}`
        : `§x${[...to.color.slice(1)].map((digit) => `§${digit}`).join("")}`;
  return (
    color +
    FLAG_NAMES.filter((flag) => to[flag])
      .map((flag) => `§${FLAGS[flag]}`)
      .join("")
  );
}

/** Writes runs with `§` codes after text that ended in style `start`. */
export function writeRuns(
  runs: readonly Run[],
  start: Style = PLAIN,
): { text: string; end: Style } {
  let style = start;
  let text = "";
  for (const run of tidy(runs)) {
    text += codesBetween(style, run.style) + run.text;
    style = run.style;
  }
  return { text, end: style };
}

/** One of the two lines of a MOTD. The game knows no alignment: spaces in front move a line, and here they are a
 * number, so nobody has to see or count them. */
export interface Line {
  runs: Run[];
  /** Spaces in front, as the file has them. */
  pad: number;
  align: Align;
}

export const textOf = (runs: readonly Run[]) => runs.map((run) => run.text).join("");

/** The spaces that put a line where `align` says. */
export function padFor(runs: readonly Run[], align: Align): number {
  const free = LINE_WIDTH - widthOf(runs);
  if (align === "left" || free <= 0 || runs.length === 0) return 0;
  return Math.round((align === "center" ? free / 2 : free) / SPACE);
}

/** People centre by eye, and other tools count widths differently. */
const CLOSE = 8;

/** Which alignment the spaces in front of a line stand for: the nearest one. An indent of its own counts as left. */
function alignOf(runs: Run[], pad: number): Align {
  const away = (align: Align) => Math.abs(pad - padFor(runs, align));
  const [nearest] = (["center", "left", "right"] as Align[]).sort((a, b) => away(a) - away(b));
  return pad > 0 && away(nearest) <= CLOSE ? nearest : "left";
}

/** Takes the spaces off the front, also those behind a colour code. */
function unpad(runs: Run[]): { runs: Run[]; pad: number } {
  let pad = 0;
  const rest = runs.map((run) => ({ ...run }));
  while (rest.length > 0) {
    const text = rest[0].text.replace(/^ +/, "");
    pad += rest[0].text.length - text.length;
    rest[0].text = text;
    if (text) break;
    rest.shift();
  }
  return { runs: rest, pad };
}

/** The two lines the server list shows; `extra` when the MOTD has more, which the game drops. */
export function readMotd(motd: string): { lines: [Line, Line]; extra: boolean } {
  const parts = motd.split(/\r?\n|\\n/);
  let style: Style = PLAIN;
  const line = (text: string): Line => {
    const { runs, end } = readRuns(text, style);
    style = end;
    const { runs: shown, pad } = unpad(runs);
    return { runs: shown, pad, align: alignOf(shown, pad) };
  };
  return { lines: [line(parts[0]), line(parts[1] ?? "")], extra: parts.length > 2 };
}

/** The MOTD as the file holds it. */
export function writeMotd(lines: readonly [Line, Line]): string {
  const [first, second] = lines.map(({ runs, pad }) => ({
    runs,
    front: runs.length > 0 ? " ".repeat(pad) : "",
  }));
  const top = writeRuns(first.runs);
  if (second.runs.length === 0) return first.front + top.text;
  return `${first.front}${top.text}\n${second.front}${writeRuns(second.runs, top.end).text}`;
}

/** A line with other text, moved to where its alignment puts it. A line somebody indented on purpose stays so. */
export function withRuns(line: Line, runs: readonly Run[]): Line {
  const next = tidy(runs);
  return { ...line, runs: next, pad: line.align === "left" ? line.pad : padFor(next, line.align) };
}

export const withAlign = (line: Line, align: Align): Line => ({
  ...line,
  align,
  pad: padFor(line.runs, align),
});

/** Changes the style of the characters from `from` to `to`. */
export function restyle(
  runs: readonly Run[],
  from: number,
  to: number,
  change: (style: Style) => Style,
): Run[] {
  let at = 0;
  return tidy(
    runs.flatMap(({ text, style }) => {
      const [start, end] = [Math.max(0, from - at), Math.max(0, to - at)];
      at += text.length;
      return [
        { text: text.slice(0, start), style },
        { text: text.slice(start, end), style: change(style) },
        { text: text.slice(end), style },
      ];
    }),
  );
}

/** The style of the character before `at`, which typing goes on with, or of the first one. */
export function styleAt(runs: readonly Run[], at: number): Style {
  let end = 0;
  for (const run of runs) {
    end += run.text.length;
    if (at <= end) return run.style;
  }
  return runs.at(-1)?.style ?? PLAIN;
}

/** The characters from `from` to `to`. */
const slice = (runs: readonly Run[], from: number, to: number): Run[] => {
  let at = 0;
  return tidy(
    runs.map(({ text, style }) => {
      const start = at;
      at += text.length;
      return { text: text.slice(Math.max(0, from - start), Math.max(0, to - start)), style };
    }),
  );
};

/** Two pasted lines put in place of the characters from `from` to `to` of the first line. What stood behind them
 * moves down with the second one, in front of what is there. `at` is where the pasted text ends. */
export function pasteLines(
  [first, second]: readonly [Line, Line],
  from: number,
  to: number,
  pasted: readonly [string, string],
): { lines: [Line, Line]; at: number } {
  const above = readRuns(pasted[0], styleAt(first.runs, from));
  const below = readRuns(pasted[1], above.end).runs;
  const rest = slice(first.runs, to, textOf(first.runs).length);
  const gap =
    second.runs.length > 0 && below.length + rest.length > 0 ? [{ text: " ", style: PLAIN }] : [];
  return {
    lines: [
      withRuns(first, [...slice(first.runs, 0, from), ...above.runs]),
      withRuns(second, [...below, ...rest, ...gap, ...second.runs]),
    ],
    at: textOf(below).length,
  };
}
