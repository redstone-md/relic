import { motion } from "motion/react";
import type { ReactNode } from "react";
import { Link, useLocation } from "wouter";

import { Icon, type IconName } from "@/components/icon";
import { Picture } from "@/components/picture";
import { StatusDot } from "@/components/status";
import { STATUS_NAMES } from "@/lib/format";
import { useI18n } from "@/lib/i18n";
import { useInstances } from "@/lib/queries";
import type { Instance } from "@/lib/types";
import { cn } from "@/lib/utils";

const ITEM =
  "relative flex shrink-0 items-center gap-3 rounded-xl px-3 text-sm font-medium outline-none transition-colors focus-visible:ring-2 focus-visible:ring-ring";

const PAGES: { href: string; icon: IconName; label: string }[] = [
  { href: "/", icon: "dashboard", label: "Overview" },
  { href: "/news", icon: "news", label: "News" },
  { href: "/players", icon: "users", label: "Players" },
  { href: "/settings", icon: "settings", label: "Settings" },
];

/** The plate under the chosen item. There is one per `group`, and it slides. */
export function Plate({ group, className }: { group: string; className?: string }) {
  return (
    <motion.span
      layoutId={group}
      aria-hidden
      transition={{ type: "spring", stiffness: 520, damping: 42 }}
      className={cn("absolute inset-0 rounded-xl bg-sidebar-accent", className)}
    />
  );
}

function Item({
  href,
  active,
  group,
  children,
  className,
}: {
  href: string;
  active: boolean;
  group: string;
  children: ReactNode;
  className?: string;
}) {
  return (
    <Link
      href={href}
      aria-current={active ? "page" : undefined}
      data-icon-trigger
      className={cn(
        ITEM,
        active ? "text-foreground" : "text-muted-foreground hover:text-foreground",
        className,
      )}
    >
      {active && <Plate group={group} />}
      {children}
    </Link>
  );
}

/** The pages of the panel: a column in the sidebar, a row on a phone. */
export function PageLinks({ group }: { group: string }) {
  const { t } = useI18n();
  const [location] = useLocation();
  return PAGES.map((page) => (
    <Item
      key={page.href}
      href={page.href}
      active={page.href === "/" ? location === "/" : location.startsWith(page.href)}
      group={group}
      className="h-11"
    >
      <Icon name={page.icon} size={18} className="relative max-sm:hidden" />
      <span className="relative">{t(page.label)}</span>
    </Item>
  ));
}

/** What a server is doing, in as few words as fit under its name. */
function State({ instance }: { instance: Instance }) {
  const { t } = useI18n();
  const { status, players, players_max } = instance.runtime;
  return (
    <span className="flex items-center gap-1.5 text-xs font-normal text-muted-foreground">
      <StatusDot status={status} className="size-1.5" />
      <span className="truncate tabular">
        {status === "running" ? `${players.length} / ${players_max}` : t(STATUS_NAMES[status])}
      </span>
    </span>
  );
}

/** Every server with its picture, a click away from any page. */
export function ServerLinks() {
  const { t } = useI18n();
  const [location] = useLocation();
  const instances = useInstances();
  const here = location.split("/")[2];
  return (
    <nav aria-label={t("Instances")} className="grid gap-1">
      {instances.data?.map((instance) => (
        <Item
          key={instance.id}
          href={`/instances/${instance.id}`}
          active={location.startsWith("/instances/") && here === instance.id}
          group="sidebar-server"
          className="h-14 px-2"
        >
          <span className="relative size-10 shrink-0 overflow-hidden rounded-[10px]">
            <Picture of={instance} size="card" />
          </span>
          <span className="relative grid min-w-0 gap-0.5">
            <span className="truncate leading-5">{instance.name}</span>
            <State instance={instance} />
          </span>
        </Item>
      ))}
      <Item
        href="/instances/new"
        active={location === "/instances/new"}
        group="sidebar-server"
        className="h-12 px-2"
      >
        <span className="relative grid size-10 shrink-0 place-items-center rounded-[10px] border border-dashed">
          <Icon name="plus" />
        </span>
        <span className="relative">{t("New instance")}</span>
      </Item>
    </nav>
  );
}
