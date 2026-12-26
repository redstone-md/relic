import {
  useEffect,
  useLayoutEffect,
  useRef,
  type ClipboardEvent,
  type KeyboardEvent,
  type RefObject,
} from "react";

import { cn } from "@/lib/utils";

import { draw, drawn, read, select, selected, type Edited, type Selected } from "./dom";
import { restyle, styleAt, type Line, type Style } from "./motd";

interface MotdLineProps {
  root: RefObject<HTMLDivElement | null>;
  line: Line;
  label: string;
  placeholder: string;
  disabled: boolean;
  /** The style the next typed character gets, chosen without a selection. */
  typing: RefObject<Style | null>;
  /** Where the caret belongs once the line shows what a button changed. */
  caret: RefObject<Selected | null>;
  onEdit: (edited: Edited) => void;
  onSelect: (selected: Selected) => void;
  /** Leaves for the other line. */
  onLeave: (way: -1 | 1) => void;
  /** Text of several lines was pasted; true when it was taken. */
  onPaste: (text: string) => boolean;
}

/** One line of the message, typed in its colours. The browser edits it and the runs are read back, so input
 * methods, autocorrection and undo of the phone work as in any field. */
export function MotdLine({
  root,
  line,
  label,
  placeholder,
  disabled,
  typing,
  caret,
  onEdit,
  onSelect,
  onLeave,
  onPaste,
}: MotdLineProps) {
  /** Where the text now being typed starts, and the style it gets when that is not its neighbour's. */
  const typed = useRef<{ from: number; style: Style | null } | null>(null);

  useLayoutEffect(() => {
    const view = root.current;
    if (!view) return;
    if (!drawn(view, line.runs)) {
      const place = caret.current ?? (document.activeElement === view ? selected(view) : null);
      draw(view, line.runs);
      if (place) select(view, place);
    }
    caret.current = null;
  }, [root, caret, line.runs]);

  useEffect(() => {
    const view = root.current;
    if (!view) return;
    // React's own event of this name does not come from every input method.
    const onBefore = (event: InputEvent) => {
      // Ctrl+B and the like would only draw what the message does not hold; the toolbar formats.
      if (event.inputType.startsWith("format")) return event.preventDefault();
      const at = selected(view);
      if (!at || typed.current || !event.inputType.startsWith("insert")) return;
      // Typed over a selection, text takes the look of what it replaces.
      typed.current = {
        from: at.from,
        style: typing.current ?? (at.to > at.from ? styleAt(line.runs, at.from + 1) : null),
      };
    };
    view.addEventListener("beforeinput", onBefore);
    return () => view.removeEventListener("beforeinput", onBefore);
  }, [root, typing, line.runs]);

  const report = () => {
    const view = root.current;
    if (!view) return;
    const edited = read(view);
    const at = edited.at ?? selected(view)?.to ?? null;
    const { from, style } = typed.current ?? { from: 0, style: null };
    typed.current = null;
    if (at !== null && style && at > from)
      edited.runs = restyle(edited.runs, from, at, () => style);
    // Drawn here, since a code alone changes nothing of the message and would stay in sight.
    if (!drawn(view, edited.runs)) {
      draw(view, edited.runs);
      if (at !== null) select(view, { from: at, to: at });
    }
    onEdit({ ...edited, at });
  };
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    // Enter and the arrows then choose a word of the input method.
    if (event.nativeEvent.isComposing) return;
    const place = root.current && selected(root.current);
    const collapsed = place && place.from === place.to;
    const go = (way: -1 | 1) => {
      event.preventDefault();
      onLeave(way);
    };
    if (event.key === "Enter" || event.key === "ArrowDown") go(1);
    else if (event.key === "ArrowUp" || (event.key === "Backspace" && collapsed && place.to === 0))
      go(-1);
  };
  const paste = (event: ClipboardEvent<HTMLDivElement>) => {
    event.preventDefault();
    const text = event.clipboardData.getData("text/plain").replace(/[\r\n]+$/, "");
    if (!onPaste(text))
      document.execCommand("insertText", false, text.replace(/(?:\\n|[\r\n\t])+/g, " "));
  };
  return (
    <div className="relative">
      <div
        ref={root}
        role="textbox"
        aria-label={label}
        aria-disabled={disabled || undefined}
        contentEditable={!disabled}
        suppressContentEditableWarning
        spellCheck={false}
        autoCapitalize="off"
        onInput={(event) => {
          if (!(event.nativeEvent as InputEvent).isComposing) report();
        }}
        onCompositionEnd={report}
        onKeyDown={onKeyDown}
        onPaste={paste}
        onFocus={() => root.current && onSelect(selected(root.current) ?? { from: 0, to: 0 })}
        // The indent of a line that is not centred is shown as room, not as spaces.
        style={
          line.align === "left" && line.pad > 0
            ? { paddingLeft: `calc(${line.pad} * 4 * var(--dot))` }
            : undefined
        }
        className={cn(
          "h-(--line) overflow-hidden rounded-[2px] leading-(--line) whitespace-pre caret-white outline-none transition-colors focus:bg-white/8",
          line.align === "center" && "text-center",
          line.align === "right" && "text-right",
        )}
      />
      {line.runs.length === 0 && (
        <span
          aria-hidden="true"
          className={cn(
            "pointer-events-none absolute inset-0 leading-(--line) text-white/25",
            line.align === "center" && "text-center",
            line.align === "right" && "text-right",
          )}
        >
          {placeholder}
        </span>
      )}
    </div>
  );
}
