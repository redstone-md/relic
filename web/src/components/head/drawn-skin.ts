/** Skin and hair of the players the panel has no skin for. */
const TONES = ["#f1c7a3", "#e0ac84", "#c68c62", "#a26a43", "#7a4b2e", "#553220"];
const HAIR = [
  "#2b1b12",
  "#5a3a22",
  "#8a5a2b",
  "#c9973f",
  "#b4532a",
  "#3a3f4a",
  "#7d8590",
  "#d8d3c5",
];
const EYES = ["#3b6fd1", "#3f8f57", "#6a4a32", "#7a4fc0", "#4a5563"];

/** Hair, skin, whites, eyes and mouth of a face, seen from the front. */
const FACES = [
  ["hhhhhhhh", "hhhhhhhh", "hsssssss", "ssssssss", "swessews", "sssnnsss", "ssmmmmss", "ssssssss"],
  ["hhhhhhhh", "hhhssshh", "hhssssss", "ssssssss", "swessews", "sssnnsss", "sssmmsss", "ssssssss"],
  ["hhhhhhhh", "hhhhhhhh", "hhhssshh", "hssssssh", "hwessewh", "hssnnssh", "hssmmssh", "hhsssshh"],
  ["hhhhhhhh", "hsshhhhh", "hsssssss", "ssssssss", "swessews", "sssnnsss", "shhmmhhs", "shhhhhhs"],
];

const drawn = new Map<string, string>();

function hash(text: string): number {
  let value = 2166136261;
  for (const char of text) value = Math.imul(value ^ char.codePointAt(0)!, 16777619);
  return value >>> 0;
}

const shade = (hex: string) =>
  `#${[1, 3, 5]
    .map((at) =>
      Math.round(parseInt(hex.slice(at, at + 2), 16) * 0.72)
        .toString(16)
        .padStart(2, "0"),
    )
    .join("")}`;

/**
 * A head for a player without a skin, laid out as in a skin file. The name
 * decides the face, so a player looks the same everywhere.
 */
export function drawnSkin(name: string): string {
  const key = name.toLowerCase();
  const known = drawn.get(key);
  if (known) return known;

  const seed = hash(key);
  const pick = <T>(from: T[], shift: number) => from[(seed >>> shift) % from.length]!;
  const skin = pick(TONES, 3);
  const hair = pick(HAIR, 9);
  const colours: Record<string, string> = {
    h: hair,
    s: skin,
    w: "#f4f4f6",
    e: pick(EYES, 15),
    n: shade(skin),
    m: shade(shade(skin)),
  };

  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 64;
  const pen = canvas.getContext("2d");
  if (!pen) return "";
  const fill = (colour: string, x: number, y: number, width: number, height: number) => {
    pen.fillStyle = colour;
    pen.fillRect(x, y, width, height);
  };
  // The crown and the back are hair; the sides are hair over skin.
  fill(hair, 8, 0, 8, 8);
  fill(shade(skin), 16, 0, 8, 8);
  fill(skin, 0, 8, 32, 8);
  fill(hair, 0, 8, 8, 4);
  fill(hair, 16, 8, 8, 4);
  fill(hair, 24, 8, 8, 7);
  pick(FACES, 21).forEach((row, y) =>
    [...row].forEach((pixel, x) => fill(colours[pixel]!, 8 + x, 8 + y, 1, 1)),
  );
  const picture = canvas.toDataURL("image/png");
  drawn.set(key, picture);
  return picture;
}
