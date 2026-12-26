import "@fontsource-variable/handjet/wght.css";
import "./motd.css";

import { useEffect, useLayoutEffect, useRef, useState } from "react";

import { Tile, TileLabel } from "@/components/common";
import { ServerIcon } from "@/components/server-icon/server-icon";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { useI18n } from "@/lib/i18n";
import type { Instance } from "@/lib/types";
import { cn } from "@/lib/utils";

import { selected } from "./dom";
import { MOTD_COLORS } from "./motd";
import { MotdLine } from "./motd-line";
import { MotdToolbar } from "./toolbar";
import { useMotd } from "./use-motd";
import { LINE_WIDTH } from "./width";

/** The entry is laid out at two screen pixels for one of the game's, then scaled to its place as a whole. */
const DOT = 2;
/** The icon with the gap before it, in the game's pixels. */
const ICON = 36;
const LARGEST = 1.25;

/** The factor that fits the entry into its frame; narrow frames put the icon above the text. */
function useFit() {
  const frame = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  useLayoutEffect(() => {
    const view = frame.current;
    if (!view) return;
    const measure = () => setWidth(view.clientWidth);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(view);
    return () => observer.disconnect();
  }, []);
  const stacked = width > 0 && width < 520;
  const size = (stacked ? LINE_WIDTH : LINE_WIDTH + ICON) * DOT;
  const scale = width > 0 ? Math.min(LARGEST, width / size) : 1;
  return { frame, width, stacked, size, scale };
}

/** Players and signal, as the list shows them on the right. */
function Status({ online, max, listed }: { online: number; max: string; listed: boolean }) {
  return (
    <span className="ml-auto flex shrink-0 items-center gap-2" style={{ color: MOTD_COLORS["7"] }}>
      {listed && (
        <span>
          {online}
          <span style={{ color: MOTD_COLORS["8"] }}>/</span>
          {max}
        </span>
      )}
      <span className={cn("flex h-3.5 items-end gap-0.5", !listed && "opacity-40")} aria-hidden>
        {[1, 2, 3, 4, 5].map((bar) => (
          <span
            key={bar}
            className="w-1"
            style={{ height: `${bar * 20}%`, backgroundColor: MOTD_COLORS[listed ? "a" : "8"] }}
          />
        ))}
      </span>
    </span>
  );
}

/**
 * The server as players see it in their multiplayer list, and the place to
 * change its message and icon: both are edited where they stand.
 */
export function ServerEntry({
  instance,
  icon,
  value,
  slots,
  listed,
  onChange,
}: {
  instance: Instance;
  icon: string | null;
  value: string;
  slots: string;
  /** Whether the server answers the list at all. */
  listed: boolean;
  onChange: (value: string) => void;
}) {
  const { t } = useI18n();
  const { lines, toolbar, tooLong, extra } = useMotd(value, onChange);
  const [code, setCode] = useState(false);
  const { frame, width, stacked, size, scale } = useFit();

  // The caret moves without an event of the field itself.
  const [first, second] = lines;
  useEffect(() => {
    const follow = () => {
      for (const line of [first, second]) {
        const root = line.root.current;
        const at = root && document.activeElement === root && selected(root);
        if (at) line.onSelect(at);
      }
    };
    document.addEventListener("selectionchange", follow);
    return () => document.removeEventListener("selectionchange", follow);
  });

  const problem = tooLong.findIndex(Boolean);
  const name = <span className="min-w-0 truncate text-white">{instance.name}</span>;
  const status = <Status online={instance.runtime.players.length} max={slots} listed={listed} />;
  const picture = <ServerIcon instance={instance} icon={icon} />;
  const text = [t("Your message"), t("Second line")].map((placeholder, index) => (
    <MotdLine
      key={index}
      {...lines[index as 0 | 1]}
      label={t("Line {number} of the message", { number: index + 1 })}
      placeholder={placeholder}
    />
  ));

  return (
    <Tile className="gap-4">
      <div className="grid gap-1">
        <TileLabel icon="news">{t("In the server list")}</TileLabel>
        <p className="text-sm text-muted-foreground">
          {t(
            "This is how players see the server. Click a line to write in it, or the icon to change it.",
          )}
        </p>
      </div>

      <div className="server-entry rounded-2xl p-4 sm:px-6 sm:py-5">
        <div ref={frame}>
          <div style={{ height: (stacked ? 112 : 64) * scale }}>
            <div
              className={cn(
                "origin-top-left font-[Handjet_Variable] text-[23px] leading-[22px] font-medium tracking-[0.03em]",
                stacked ? "grid content-start gap-2" : "flex gap-2",
              )}
              style={{
                width: size,
                marginLeft: Math.max(0, (width - size * scale) / 2),
                transform: `scale(${scale})`,
                ["--line" as string]: "20px",
                ["--dot" as string]: `${DOT}px`,
              }}
            >
              {stacked ? (
                <>
                  <div className="flex items-center gap-3">
                    {picture}
                    <div className="grid min-w-0 flex-1 gap-1 text-[30px] leading-[32px]">
                      {name}
                      <div className="flex">{status}</div>
                    </div>
                  </div>
                  <div>{text}</div>
                </>
              ) : (
                <>
                  {picture}
                  <div style={{ width: LINE_WIDTH * DOT }} className="min-w-0">
                    <div className="flex items-center gap-3">
                      {name}
                      {status}
                    </div>
                    {text}
                  </div>
                </>
              )}
            </div>
          </div>
        </div>
      </div>

      {code ? (
        <div className="flex flex-wrap items-end gap-3">
          <Textarea
            aria-label={t("Message with its codes")}
            rows={2}
            spellCheck={false}
            value={value}
            onChange={(event) => onChange(event.target.value)}
            className="min-h-0 flex-1 resize-none font-mono"
          />
          <Button variant="secondary" onClick={() => setCode(false)}>
            {t("Hide the codes")}
          </Button>
        </div>
      ) : (
        <MotdToolbar {...toolbar} onCode={() => setCode(true)} />
      )}

      <p
        role={problem >= 0 ? "status" : undefined}
        className={cn("text-xs", problem >= 0 || extra ? "text-warn" : "text-muted-foreground")}
      >
        {problem >= 0
          ? t("Line {number} is wider than the list: the game cuts its end off.", {
              number: problem + 1,
            })
          : extra
            ? t(
                "The message has more than two lines, and the game shows two. An edit keeps only those.",
              )
            : t("Select some text and press a colour.")}
      </p>
    </Tile>
  );
}
