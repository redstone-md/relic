import "./head.css";

import { type CSSProperties, useMemo, useRef } from "react";

import { useUsers } from "@/lib/queries";
import { cn } from "@/lib/utils";

import { drawnSkin } from "./drawn-skin";
import { useGaze } from "./use-gaze";

/** The sides of a head: where they are in the skin, the turn that puts them on the cube, their light. */
const SIDES = [
  { col: 1, row: 1, turn: "rotateY(0deg)", light: 1 },
  { col: 0, row: 1, turn: "rotateY(-90deg)", light: 0.72 },
  { col: 2, row: 1, turn: "rotateY(90deg)", light: 0.72 },
  { col: 3, row: 1, turn: "rotateY(180deg)", light: 0.6 },
  { col: 1, row: 0, turn: "rotateX(90deg)", light: 1.08 },
  { col: 2, row: 0, turn: "rotateX(-90deg)", light: 0.5 },
];
/** The hat's sides start four further on. */
const HAT = 4;

/** These two play upside down, as they do in the game. */
const TURNED = new Set(["dinnerbone", "grumm"]);

const vars = (values: Record<`--${string}`, string | number>) => values as CSSProperties;
const place = (col: number, row: number) => ({ "--col": col, "--row": row });

/** The skin of an account on this panel, or a face drawn for the name. */
function useSkin(name: string): string {
  const users = useUsers();
  const sha256 = useMemo(
    () =>
      users.data?.find((user) => user.username.toLowerCase() === name.toLowerCase())?.skin_sha256,
    [users.data, name],
  );
  return sha256 ? `/api/yggdrasil/textures/${sha256}` : drawnSkin(name);
}

/**
 * A player as the head of their skin. Within a `data-gaze` element it turns
 * towards the pointer. The name always stands beside it, so it is decoration.
 */
export function PlayerHead({
  name,
  size = 24,
  className,
}: {
  name: string;
  /** Edge in pixels; a multiple of 8 keeps the pixels of a skin square. */
  size?: 16 | 24 | 32 | 40;
  className?: string;
}) {
  const root = useRef<HTMLSpanElement>(null);
  const cube = useGaze(root, true, true);
  const skin = useSkin(name);
  return (
    <span
      ref={root}
      aria-hidden="true"
      style={vars({ "--head": `${size}px`, "--skin": `url("${skin}")` })}
      className={cn(
        "head",
        cube && "head-stage",
        TURNED.has(name.toLowerCase()) && "head-turned",
        className,
      )}
    >
      {cube ? (
        <span className="head-cube">
          {[0, HAT].map((from) => (
            <span key={from} className={from ? "head-hat" : "head-base"}>
              {SIDES.map(({ col, row, turn, light }) => (
                <span
                  key={turn}
                  className="head-side head-shade"
                  style={vars({ ...place(from + col, row), "--turn": turn, "--light": light })}
                />
              ))}
            </span>
          ))}
        </span>
      ) : (
        <>
          <span className="head-side" style={vars(place(1, 1))} />
          <span className="head-side" style={vars(place(HAT + 1, 1))} />
        </>
      )}
    </span>
  );
}

/** The players on a server, as a row of heads; the rest is counted. */
export function HeadRow({ names, most = 6 }: { names: string[]; most?: number }) {
  if (names.length === 0) return null;
  const rest = names.length - most;
  return (
    <span className="flex items-center gap-1.5" title={names.join(", ")}>
      {names.slice(0, most).map((name) => (
        <PlayerHead key={name} name={name} />
      ))}
      {rest > 0 && <span className="text-xs font-medium tabular">+{rest}</span>}
    </span>
  );
}
