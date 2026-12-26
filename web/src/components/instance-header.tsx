import { AnimatePresence, motion } from "motion/react";
import { type RefObject, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { Link } from "wouter";

import { Icon, type IconName } from "@/components/icon";
import { Picture } from "@/components/picture";
import { PowerControls } from "@/components/power";
import { Plate } from "@/components/sidebar";
import { ON_PICTURE, StatusChip, StatusDot } from "@/components/status";
import { LOADER_NAMES } from "@/lib/format";
import { useI18n } from "@/lib/i18n";
import { useSettings } from "@/lib/queries";
import type { Instance } from "@/lib/types";
import { cn } from "@/lib/utils";

export interface Tab {
  id: string;
  label: string;
  icon: IconName;
}

/** The address players type, as a button that copies it. */
function Address({ instance }: { instance: Instance }) {
  const { t } = useI18n();
  const settings = useSettings();
  const address = `${settings.data?.public_host || window.location.hostname}:${instance.port}`;

  const copy = () => {
    void navigator.clipboard
      .writeText(address)
      .then(() => toast.success(t("Address copied")))
      .catch(() => toast.error(t("The browser refused to copy the address")));
  };

  return (
    <button
      type="button"
      onClick={copy}
      data-icon-trigger
      title={t("Copy the address")}
      className={cn(
        ON_PICTURE,
        "h-10 min-w-0 cursor-pointer gap-2.5 rounded-xl px-4 font-mono text-sm outline-none transition-colors hover:bg-black/70 focus-visible:ring-2 focus-visible:ring-ring",
      )}
    >
      <span className="truncate">{address}</span>
      <Icon name="copy" className="opacity-70" />
      <span className="sr-only">{t("Copy the address")}</span>
    </button>
  );
}

/** Whether an element has scrolled out of the window. */
function useGone(target: RefObject<HTMLElement | null>): boolean {
  const [gone, setGone] = useState(false);
  useEffect(() => {
    if (!target.current) return;
    const watcher = new IntersectionObserver(([entry]) => setGone(!entry!.isIntersecting));
    watcher.observe(target.current);
    return () => watcher.disconnect();
  }, [target]);
  return gone;
}

/**
 * The top of a server's page: its landscape, and the tabs under it. The tabs
 * stay in view, and take the power buttons along once the landscape is gone,
 * so the server can be stopped from any depth of any tab.
 */
export function InstanceHeader({
  instance,
  tabs,
  active,
}: {
  instance: Instance;
  tabs: Tab[];
  active: string;
}) {
  const { t } = useI18n();
  const hero = useRef<HTMLElement>(null);
  const chosen = useRef<HTMLAnchorElement>(null);
  const gone = useGone(hero);
  const { status, players, players_max } = instance.runtime;

  // On a narrow window the chosen tab may be off the end of the row, also once
  // the power buttons have taken their part of it.
  useEffect(() => {
    const reveal = () => chosen.current?.scrollIntoView({ block: "nearest", inline: "center" });
    reveal();
    const settled = setTimeout(reveal, 260);
    return () => clearTimeout(settled);
  }, [active, gone]);

  return (
    <>
      <header
        ref={hero}
        className="relative flex min-h-60 flex-col justify-end gap-4 overflow-hidden rounded-3xl bg-black p-6 text-white"
      >
        <div className="absolute inset-0">
          <Picture of={instance} size="wide" className="object-[center_60%]" />
          <div className="absolute inset-0 bg-linear-to-t from-black/85 via-black/30 to-transparent" />
        </div>
        <div className="relative grid min-w-0 gap-2">
          <StatusChip status={status}>
            {status === "running" &&
              t("{online} of {max} playing", { online: players.length, max: players_max })}
          </StatusChip>
          <h1 className="text-4xl leading-tight font-black tracking-tight text-balance break-words sm:text-6xl">
            {instance.name}
          </h1>
        </div>
        <div className="relative flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
          <p className="text-sm text-white/80">
            {LOADER_NAMES[instance.loader.type]}
            {instance.loader.version && ` ${instance.loader.version}`}, Minecraft{" "}
            {instance.minecraft_version}, Java {instance.java_major}
          </p>
          <div className="dark flex min-w-0 flex-wrap items-center gap-2 text-foreground">
            <Address instance={instance} />
            <PowerControls instance={instance} />
          </div>
        </div>
      </header>

      <div className="sticky top-3 z-20 flex items-center gap-2 rounded-tile border bg-popover p-1.5 shadow-lifted before:absolute before:inset-x-0 before:-top-3.25 before:h-3 before:bg-(--canvas)">
        <nav
          className="flex min-w-0 flex-1 gap-0.5 overflow-x-auto [scrollbar-width:none]"
          aria-label={t("{name} sections", { name: instance.name })}
        >
          {tabs.map((tab) => {
            const here = tab.id === active;
            const base = `/instances/${instance.id}`;
            return (
              <Link
                key={tab.id}
                ref={here ? chosen : undefined}
                href={tab.id === "console" ? base : `${base}/${tab.id}`}
                aria-current={here ? "page" : undefined}
                data-icon-trigger
                className={cn(
                  "relative flex h-10 shrink-0 items-center gap-2 rounded-xl px-3.5 text-sm font-medium whitespace-nowrap text-muted-foreground outline-none transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
                  here && "text-primary-foreground hover:text-primary-foreground",
                )}
              >
                {here && <Plate group="instance-tab" className="bg-primary" />}
                <Icon name={tab.icon} className="relative" />
                <span className="relative">{t(tab.label)}</span>
              </Link>
            );
          })}
        </nav>
        <AnimatePresence initial={false}>
          {gone && (
            <motion.div
              initial={{ width: 0, opacity: 0 }}
              animate={{ width: "auto", opacity: 1 }}
              exit={{ width: 0, opacity: 0 }}
              transition={{ duration: 0.22, ease: "easeOut" }}
              className="shrink-0 overflow-hidden"
            >
              <div className="flex items-center gap-3 border-l pr-0.5 pl-3">
                <StatusDot status={status} />
                <PowerControls instance={instance} compact />
              </div>
            </motion.div>
          )}
        </AnimatePresence>
      </div>
    </>
  );
}
