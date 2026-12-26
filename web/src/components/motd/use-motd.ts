import { useMemo, useRef, useState } from "react";

import { selected, type Edited, type Selected } from "./dom";
import {
  pasteLines,
  PLAIN,
  readMotd,
  readRuns,
  restyle,
  styleAt,
  textOf,
  withAlign,
  withRuns,
  writeMotd,
  type Line,
  type Style,
} from "./motd";
import { type Align, LINE_WIDTH, widthOf } from "./width";

/** Spaces in front that fit beside a full line are the game's rounding, not a mistake. */
const SLACK = 4;

/** The message as two lines, with what the toolbar does to them. */
export function useMotd(value: string, set: (value: string) => void) {
  // Alignment is spaces in front of text, so what was chosen for an empty line waits here.
  const [aligned, setAligned] = useState<readonly [Align, Align]>(["left", "left"]);
  const motd = useMemo(() => {
    const { lines, extra } = readMotd(value);
    const place = (line: Line, align: Align) =>
      line.runs.length === 0 ? withAlign(line, align) : line;
    return {
      lines: [place(lines[0], aligned[0]), place(lines[1], aligned[1])] as [Line, Line],
      extra,
    };
  }, [value, aligned]);
  const roots = [useRef<HTMLDivElement>(null), useRef<HTMLDivElement>(null)] as const;
  const typing = useRef<Style | null>(null);
  const carets = [useRef<Selected | null>(null), useRef<Selected | null>(null)] as const;
  // The place the caret was last at; a button also works after the focus moved to it.
  const [place, setPlace] = useState<{ line: 0 | 1; at: Selected } | null>(null);
  const [picked, setPicked] = useState<Style | null>(null);

  const save = (lines: readonly [Line, Line]) => {
    if (lines.some((line, index) => line.align !== aligned[index]))
      setAligned([lines[0].align, lines[1].align]);
    set(writeMotd(lines));
  };
  const write = (index: 0 | 1, line: Line) =>
    save(index === 0 ? [line, motd.lines[1]] : [motd.lines[0], line]);
  const now = (): { line: 0 | 1; at: Selected } | null => {
    for (const line of [0, 1] as const) {
      const root = roots[line].current;
      const at = root && document.activeElement === root && selected(root);
      if (at) return { line, at };
    }
    return place;
  };

  const style = picked ?? (place ? styleAt(motd.lines[place.line].runs, place.at.to) : PLAIN);

  /** Styles the selection, or the next typed text when there is only a caret, or everything without either. */
  const restyleWith = (change: (style: Style) => Style) => {
    const target = now();
    if (!target) {
      save(
        motd.lines.map((line) =>
          withRuns(
            line,
            line.runs.map((run) => ({ ...run, style: change(run.style) })),
          ),
        ) as [Line, Line],
      );
      return;
    }
    const { line, at } = target;
    if (at.from === at.to) {
      typing.current = change(typing.current ?? style);
      setPicked(typing.current);
      roots[line].current?.focus();
      return;
    }
    carets[line].current = at;
    write(line, withRuns(motd.lines[line], restyle(motd.lines[line].runs, at.from, at.to, change)));
  };

  const line = (index: 0 | 1) => ({
    root: roots[index],
    line: motd.lines[index],
    typing,
    caret: carets[index],
    disabled: false,
    onEdit: ({ runs, at, next }: Edited) => {
      write(index, withRuns(motd.lines[index], runs));
      if (at !== null) setPlace({ line: index, at: { from: at, to: at } });
      // Without a code the text just typed carries the style on.
      typing.current = next;
      setPicked(next);
    },
    onSelect: (at: Selected) => {
      const moved = place?.line !== index || place.at.from !== at.from || place.at.to !== at.to;
      if (!moved) return;
      typing.current = null;
      setPicked(null);
      setPlace({ line: index, at });
    },
    onLeave: (way: -1 | 1) => {
      const next = index + way;
      if (next === 0 || next === 1) roots[next].current?.focus();
    },
    onPaste: (text: string) => {
      const [first, second] = text.split(/\r?\n|\\n/);
      const root = roots[index].current;
      const at = root && selected(root);
      if (index !== 0 || second === undefined || !at) return false;
      const all = at.from === 0 && at.to === textOf(motd.lines[0].runs).length;
      if (!all) {
        const pasted = pasteLines(motd.lines, at.from, at.to, [first, second]);
        save(pasted.lines);
        carets[1].current = { from: pasted.at, to: pasted.at };
        roots[1].current?.focus();
        return true;
      }
      // A message copied whole takes the place of the old one.
      // As in the game, the second line goes on in the style the first one ends in.
      const above = readRuns(first.trim());
      const below = readRuns(second.trim(), above.end);
      save([withRuns(motd.lines[0], above.runs), withRuns(motd.lines[1], below.runs)]);
      return true;
    },
  });

  return {
    lines: [line(0), line(1)] as const,
    extra: motd.extra,
    tooLong: motd.lines.map(
      (one) =>
        widthOf(one.runs) + Math.max(0, one.align === "left" ? one.pad * 4 : 0) >
        LINE_WIDTH + SLACK,
    ),
    toolbar: {
      style,
      align: motd.lines[place?.line ?? 0].align,
      onColor: (color: Style["color"]) => restyleWith((old) => ({ ...old, color })),
      onFlag: (flag: Exclude<keyof Style, "color">) => {
        const on = !style[flag];
        restyleWith((old) => ({ ...old, [flag]: on }));
      },
      onClear: () => restyleWith(() => PLAIN),
      onAlign: (align: Align) => {
        const at = now();
        if (at) write(at.line, withAlign(motd.lines[at.line], align));
        else save(motd.lines.map((one) => withAlign(one, align)) as [Line, Line]);
      },
    },
  };
}
