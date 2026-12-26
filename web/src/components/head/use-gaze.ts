import { useEffect, useState, type RefObject } from "react";

const motionAllowed = () => !window.matchMedia("(prefers-reduced-motion: reduce)").matches;

/** How far a head turns, in degrees, and the distance in pixels at which it is turned half of that. */
const YAW = 62;
const PITCH = 38;
const NEAR = 110;
/** Time for the head to look ahead again before it turns flat. */
const SETTLE_MS = 220;

/**
 * Lets a head follow the pointer while it moves over the nearest `data-gaze` element. With `sleeps` the head is a
 * cube only then: a long list would otherwise keep a thousand sides in the compositor. Returns whether it is one.
 */
export function useGaze(
  root: RefObject<HTMLElement | null>,
  sleeps: boolean,
  enabled: boolean,
): boolean {
  const [awake, setAwake] = useState(false);
  useEffect(() => {
    const view = root.current;
    const zone = view?.closest<HTMLElement>("[data-gaze]");
    if (!view || !zone || !enabled || !motionAllowed()) return;
    let frame = 0;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const look = (yaw: string, pitch: string) => {
      view.style.setProperty("--yaw", yaw);
      view.style.setProperty("--pitch", pitch);
    };
    const onMove = (event: PointerEvent) => {
      if (event.pointerType !== "mouse") return;
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => {
        const box = view.getBoundingClientRect();
        const turn = (away: number, most: number) =>
          `${((most * away) / (Math.abs(away) + NEAR)).toFixed(1)}deg`;
        look(
          turn(event.clientX - box.left - box.width / 2, YAW),
          turn(box.top + box.height / 2 - event.clientY, PITCH),
        );
      });
    };
    const onEnter = (event: PointerEvent) => {
      if (event.pointerType !== "mouse") return;
      clearTimeout(timer);
      if (sleeps) {
        look("0deg", "0deg");
        setAwake(true);
      }
    };
    const onLeave = () => {
      cancelAnimationFrame(frame);
      if (!sleeps)
        return void ["--yaw", "--pitch"].forEach((name) => view.style.removeProperty(name));
      look("0deg", "0deg");
      timer = setTimeout(() => setAwake(false), SETTLE_MS);
    };
    zone.addEventListener("pointerenter", onEnter);
    zone.addEventListener("pointermove", onMove);
    zone.addEventListener("pointerleave", onLeave);
    return () => {
      cancelAnimationFrame(frame);
      clearTimeout(timer);
      setAwake(false);
      zone.removeEventListener("pointerenter", onEnter);
      zone.removeEventListener("pointermove", onMove);
      zone.removeEventListener("pointerleave", onLeave);
    };
  }, [root, sleeps, enabled]);
  return awake;
}
