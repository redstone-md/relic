import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type KeyboardEvent,
  type PointerEvent,
} from "react";

import { ActionButton } from "@/components/common";
import { Icon } from "@/components/icon";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Slider } from "@/components/ui/slider";
import { useI18n } from "@/lib/i18n";
import { cn } from "@/lib/utils";

import { type Crop, cutIcon, fit, openPicture, START } from "./crop";

/** Pixels a side of the cutting frame on the screen. */
const FRAME = 256;
const MOST = 6;
/** How far an arrow key moves the picture, in frames. */
const STEPS: Record<string, [number, number]> = {
  ArrowLeft: [-0.02, 0],
  ArrowRight: [0.02, 0],
  ArrowUp: [0, -0.02],
  ArrowDown: [0, 0.02],
};

interface IconDialogProps {
  open: boolean;
  busy: boolean;
  /** A picture dropped on the icon, to start with. */
  file?: File;
  current: string | null;
  /** The server's landscape, offered as a picture to cut. */
  scene: string;
  onClose: () => void;
  /** The new icon as a data URL, `null` for none. */
  onPick: (icon: string | null) => void;
}

/** Chooses a picture and cuts a square out of it: drag moves it, the slider or the wheel zooms. */
export function IconDialog({ open, busy, file, current, scene, onClose, onPick }: IconDialogProps) {
  const { t } = useI18n();
  const [picture, setPicture] = useState<HTMLImageElement>();
  const [crop, setCrop] = useState<Crop>(START);
  const [failed, setFailed] = useState(false);
  const input = useRef<HTMLInputElement>(null);
  const grip = useRef<{ x: number; y: number } | null>(null);
  /** Counts the pictures asked for: one that opens late must not replace a later one. */
  const asked = useRef(0);

  const clear = useCallback(() => {
    asked.current++;
    setPicture(undefined);
    setFailed(false);
  }, []);
  const load = useCallback(
    async (source: Blob | string) => {
      clear();
      const turn = asked.current;
      const next = await openPicture(source).catch(() => undefined);
      if (turn !== asked.current) return;
      setPicture(next);
      setCrop(START);
      setFailed(!next);
    },
    [clear],
  );
  useEffect(() => {
    clear();
    if (open && file) void load(file);
  }, [open, file, clear, load]);

  const pan = (x: number, y: number) =>
    picture && setCrop((was) => fit(picture, { ...was, x: was.x + x, y: was.y + y }));
  const zoom = (value: number) =>
    picture && setCrop((was) => fit(picture, { ...was, zoom: Math.min(MOST, Math.max(1, value)) }));
  const nudge = (event: KeyboardEvent) => {
    const step = STEPS[event.key];
    if (!step) return;
    event.preventDefault();
    pan(...step);
  };
  const move = (event: PointerEvent) => {
    if (!grip.current) return;
    const [x, y] = [event.clientX - grip.current.x, event.clientY - grip.current.y];
    grip.current = { x: event.clientX, y: event.clientY };
    pan(x / FRAME, y / FRAME);
  };
  const release = () => {
    grip.current = null;
  };

  const side = picture && Math.min(picture.naturalWidth, picture.naturalHeight);
  /** One axis of the picture on the screen: its length, and where it starts. */
  const lay = (length: number, shift: number) => {
    const shown = (length / side!) * crop.zoom * FRAME;
    return [shown, FRAME / 2 + shift * FRAME - shown / 2] as const;
  };
  const [width, left] = side ? lay(picture.naturalWidth, crop.x) : [0, 0];
  const [height, top] = side ? lay(picture.naturalHeight, crop.y) : [0, 0];

  return (
    <Dialog open={open} onOpenChange={(next) => !next && onClose()}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>{t("Server icon")}</DialogTitle>
          <DialogDescription>
            {t("Any picture works. Drag it to choose the square players see.")}
          </DialogDescription>
        </DialogHeader>
        {picture && side ? (
          <div className="grid justify-items-center gap-4">
            <div className="flex items-end gap-5">
              <div
                role="group"
                tabIndex={0}
                aria-label={t("The part of the picture to use; the arrow keys move it")}
                onKeyDown={nudge}
                onPointerDown={(event) => {
                  event.currentTarget.setPointerCapture(event.pointerId);
                  grip.current = { x: event.clientX, y: event.clientY };
                }}
                onPointerMove={move}
                onPointerUp={release}
                onPointerCancel={release}
                onWheel={(event) => zoom(crop.zoom * (event.deltaY < 0 ? 1.08 : 0.92))}
                style={{ width: FRAME, height: FRAME }}
                className="relative cursor-grab touch-none overflow-hidden rounded-2xl bg-console outline-none focus-visible:ring-3 focus-visible:ring-ring active:cursor-grabbing"
              >
                <img
                  src={picture.src}
                  alt=""
                  draggable={false}
                  className={cn(
                    "absolute max-w-none select-none",
                    side < 128 && "[image-rendering:pixelated]",
                  )}
                  style={{ width, height, left, top }}
                />
              </div>
              <img
                src={cutIcon(picture, crop)}
                alt=""
                className="size-16 rounded-lg [image-rendering:pixelated] max-[26rem]:hidden"
              />
            </div>
            <label className="flex w-full max-w-xs items-center gap-3 text-sm text-muted-foreground">
              <span className="shrink-0">{t("Zoom")}</span>
              <Slider
                aria-label={t("Zoom")}
                min={1}
                max={MOST}
                step={0.05}
                value={[crop.zoom]}
                onValueChange={([value]) => zoom(value!)}
              />
            </label>
          </div>
        ) : (
          <button
            type="button"
            onClick={() => input.current?.click()}
            onDragOver={(event) => event.preventDefault()}
            onDrop={(event) => {
              event.preventDefault();
              if (event.dataTransfer.files[0]) void load(event.dataTransfer.files[0]);
            }}
            className="grid min-h-44 cursor-pointer place-items-center content-center gap-3 rounded-2xl border border-dashed bg-muted/40 p-6 text-sm text-muted-foreground outline-none transition-colors hover:border-primary/60 hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50"
          >
            {current ? (
              <img
                src={current}
                alt=""
                className="size-16 rounded-lg [image-rendering:pixelated]"
              />
            ) : (
              <Icon name="upload" size={28} />
            )}
            {t("Drop a picture here or click to choose one")}
          </button>
        )}
        {failed && (
          <p role="alert" className="text-sm text-destructive">
            {t("The browser cannot open this picture")}
          </p>
        )}
        <div className="flex flex-wrap gap-2">
          {picture && (
            <Button size="sm" variant="secondary" onClick={() => input.current?.click()}>
              <Icon name="upload" />
              {t("Another picture")}
            </Button>
          )}
          <Button size="sm" variant="secondary" onClick={() => void load(scene)}>
            <img src={scene} alt="" className="size-4 rounded-sm object-cover" />
            {t("From the landscape")}
          </Button>
          {current && !picture && (
            <Button size="sm" variant="destructive" disabled={busy} onClick={() => onPick(null)}>
              <Icon name="delete" />
              {t("Remove")}
            </Button>
          )}
        </div>
        <input
          ref={input}
          type="file"
          accept="image/*"
          className="hidden"
          onChange={(event) => {
            if (event.target.files?.[0]) void load(event.target.files[0]);
            event.target.value = "";
          }}
        />
        <DialogFooter>
          <Button variant="ghost" onClick={onClose}>
            {t("Cancel")}
          </Button>
          <ActionButton
            icon="check"
            busy={busy}
            disabled={!picture}
            onClick={() => picture && onPick(cutIcon(picture, crop))}
          >
            {t("Use this icon")}
          </ActionButton>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
