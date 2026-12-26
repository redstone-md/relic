import { cssOf, PLAIN, readRuns, textOf, tidy, type Run, type Style } from "./motd";

/** What the browser puts into an empty element to hold the caret. */
const HOLDERS = /[\u200b\n\r]/g;

/** One span a run; the style travels in an attribute, so text typed inside it belongs to it. */
export function draw(root: HTMLElement, runs: readonly Run[]) {
  root.replaceChildren(
    ...runs.map(({ text, style }) => {
      const span = document.createElement("span");
      span.dataset.style = JSON.stringify(style);
      span.className = "motd-run";
      if (style.obfuscated) span.dataset.obfuscated = "";
      Object.assign(span.style, cssOf(style));
      span.textContent = text;
      return span;
    }),
  );
}

/** Whether `root` still shows `runs` as they were drawn; the browser puts elements of its own into it at times. */
export const drawn = (root: HTMLElement, runs: readonly Run[]) =>
  root.childNodes.length === runs.length &&
  [...root.childNodes].every(
    (node, index) =>
      node instanceof HTMLElement &&
      node.dataset.style === JSON.stringify(runs[index].style) &&
      node.childElementCount === 0 &&
      node.textContent === runs[index].text,
  );

const clean = (text: string) => text.replace(HOLDERS, "").replaceAll("\u00a0", " ");
const CODE_AT_END = /§[0-9a-fk-orx]$/i;

export interface Edited {
  runs: Run[];
  /** Where the caret is once the codes are out of the text; `null` when it is not in a text. */
  at: number | null;
  /** The style of a code right before the caret, which the next character gets. */
  next: Style | null;
}

/** The line as the browser left it after an edit. Codes somebody typed or pasted work too. */
export function read(root: HTMLElement): Edited {
  const runs: Run[] = [];
  const selection = document.getSelection();
  let at: number | null = null;
  let next: Style | null = null;
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const whole = walker.currentNode.textContent ?? "";
    const text = clean(whole);
    const holder = walker.currentNode.parentElement?.closest<HTMLElement>("[data-style]");
    const style =
      holder && root.contains(holder)
        ? (JSON.parse(holder.dataset.style ?? "null") as Style)
        : (runs.at(-1)?.style ?? PLAIN);
    if (walker.currentNode === selection?.focusNode) {
      let before = clean(whole.slice(0, selection.focusOffset));
      // A sign typed in front of a letter takes it as its code.
      if (before.endsWith("§")) before = text.slice(0, before.length + 1);
      const shown = readRuns(before, style);
      at = textOf([...runs, ...shown.runs]).length;
      if (CODE_AT_END.test(before)) next = shown.end;
    }
    runs.push(...readRuns(text, style).runs);
  }
  return { runs: tidy(runs), at, next };
}

export interface Selected {
  from: number;
  to: number;
}

/** The selection in characters, when it lies in `root`. */
export function selected(root: HTMLElement): Selected | null {
  const selection = document.getSelection();
  if (!selection?.rangeCount) return null;
  const range = selection.getRangeAt(0);
  if (!root.contains(range.startContainer) || !root.contains(range.endContainer)) return null;
  const before = range.cloneRange();
  before.selectNodeContents(root);
  before.setEnd(range.startContainer, range.startOffset);
  const from = before.toString().replace(HOLDERS, "").length;
  return { from, to: from + range.toString().replace(HOLDERS, "").length };
}

export function select(root: HTMLElement, { from, to }: Selected) {
  const range = document.createRange();
  range.selectNodeContents(root);
  range.collapse(false);
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  let at = 0;
  let started = false;
  while (walker.nextNode()) {
    const node = walker.currentNode;
    const length = node.textContent?.length ?? 0;
    if (!started && from <= at + length) {
      range.setStart(node, from - at);
      started = true;
    }
    if (started && to <= at + length) {
      range.setEnd(node, to - at);
      break;
    }
    at += length;
  }
  const selection = document.getSelection();
  selection?.removeAllRanges();
  selection?.addRange(range);
}
