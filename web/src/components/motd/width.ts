import type { Run } from "./motd.ts";

export type Align = "left" | "center" | "right";

/** Room for a line in the server list, in the game's pixels. */
export const LINE_WIDTH = 271;
/** What a space takes. */
export const SPACE = 4;

/** Advance widths of the game's font; most characters take 6. */
const WIDTHS: Record<number, string> = {
  2: "·і!',.:;i|",
  3: "•`l",
  4: ' ІЇї"()*I[]t{}',
  5: "гк●ѓќ<>fk",
  7: "ЊЋДЦЪдщъыњ–▶ђћ@~«»≈",
  8: "ЂЉЖФШЫЮюљ…☆★",
  9: "Щ—",
  10: "№",
};
const WIDTH = new Map(
  Object.entries(WIDTHS).flatMap(([width, chars]) =>
    [...chars].map((char) => [char, Number(width)] as const),
  ),
);

/** How wide runs are in the game's pixels; bold adds one to every character. */
export const widthOf = (runs: readonly Run[]) =>
  runs.reduce(
    (sum, { text, style }) =>
      [...text].reduce((line, char) => line + (WIDTH.get(char) ?? 6) + (style.bold ? 1 : 0), sum),
    0,
  );
