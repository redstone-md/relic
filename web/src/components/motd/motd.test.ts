import assert from "node:assert/strict";
import { test } from "node:test";

import {
  PLAIN,
  padFor,
  pasteLines,
  readMotd,
  restyle,
  textOf,
  withAlign,
  withRuns,
  writeMotd,
} from "./motd.ts";

const FTB =
  "          §3§l≈ §b§lFTB §f§lOCEANBLOCK §b§l2 §3§l≈\n    §7Глубже, чем кажется §8• §aавтобэкапы §8• §e1.23.2";

test("a MOTD is written back as it was, its spaces read as alignment", () => {
  for (const motd of [
    FTB,
    "A Minecraft Server",
    "",
    "§x§f§f§0§0§a§9Hex§r plain",
    "one\n§ctwo",
    "   indented",
  ]) {
    assert.equal(writeMotd(readMotd(motd).lines), motd);
  }
  const [first, second] = readMotd(FTB).lines;
  assert.equal(textOf(first.runs), "≈ FTB OCEANBLOCK 2 ≈");
  assert.deepEqual([first.align, second.align], ["center", "center"]);
  assert.equal(readMotd("a\\nb\nc").extra, true);
});

test("a style goes on into the second line, as in the game", () => {
  const { lines } = readMotd("§aone\ntwo");
  assert.equal(lines[1].runs[0].style.color, "a");
  const plain = withRuns(lines[1], [{ text: "two", style: PLAIN }]);
  assert.equal(writeMotd([lines[0], plain]), "§aone\n§rtwo");
});

test("colour and centring change only what they should", () => {
  const [line, empty] = readMotd("Hello world").lines;
  const coloured = withRuns(
    line,
    restyle(line.runs, 6, 11, (style) => ({ ...style, color: "c", bold: true })),
  );
  assert.equal(writeMotd([coloured, empty]), "Hello §c§lworld");
  const centred = withAlign(coloured, "center");
  assert.equal(centred.pad, padFor(coloured.runs, "center"));
  assert.ok(centred.pad > 20);
  assert.equal(writeMotd([withAlign(centred, "left"), empty]), "Hello §c§lworld");
});

test("two lines pasted into a text keep what was there", () => {
  const paste = (motd: string, from: number, to: number) => {
    const { lines, at } = pasteLines(readMotd(motd).lines, from, to, ["§aA", "B"]);
    return [writeMotd(lines), at];
  };
  assert.deepEqual(paste("Hello", 2, 3), ["He§aA\nB§rlo", 1]);
  assert.deepEqual(paste("Hello\nWorld", 5, 5), ["Hello§aA\nB§r World", 1]);
});
