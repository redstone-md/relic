import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { Link, useLocation } from "wouter";

import { PlayerHead } from "@/components/head/player-head";
import { Icon, type IconName } from "@/components/icon";
import { PageLinks, ServerLinks } from "@/components/sidebar";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { api } from "@/lib/api";
import { useSampler } from "@/lib/history";
import { useI18n } from "@/lib/i18n";
import { keys } from "@/lib/queries";
import { useTheme } from "@/lib/theme";
import type { User } from "@/lib/types";
import { cn } from "@/lib/utils";

const ROUND =
  "grid size-9 shrink-0 cursor-pointer place-items-center rounded-full lg:size-8 text-muted-foreground outline-none transition-colors hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:bg-accent data-[state=open]:text-foreground";

export function Brand({ className }: { className?: string }) {
  return (
    <span className={cn("flex items-center gap-3", className)}>
      <span className="grid size-9 place-items-center rounded-[11px] bg-primary text-primary-foreground">
        <Icon name="pickaxe" size={20} />
      </span>
      <span className="text-xl font-extrabold tracking-tight">Relic</span>
    </span>
  );
}

function IconButton({
  label,
  icon,
  onClick,
}: {
  label: string;
  icon: IconName;
  onClick: () => void;
}) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <button type="button" aria-label={label} data-icon-trigger onClick={onClick} className={ROUND}>
          <Icon name={icon} />
        </button>
      </TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  );
}

/** The languages the panel speaks, each under the name it gives itself. */
function LanguageMenu() {
  const { t, language, setLanguage, locales } = useI18n();
  return (
    <DropdownMenu>
      <Tooltip>
        <TooltipTrigger asChild>
          <DropdownMenuTrigger asChild>
            <button type="button" aria-label={t("Language")} data-icon-trigger className={ROUND}>
              <Icon name="earth" />
            </button>
          </DropdownMenuTrigger>
        </TooltipTrigger>
        <TooltipContent>{t("Language")}</TooltipContent>
      </Tooltip>
      <DropdownMenuContent align="end" sideOffset={8} className="min-w-40">
        <DropdownMenuRadioGroup value={language} onValueChange={setLanguage}>
          {locales.map((locale) => (
            <DropdownMenuRadioItem key={locale.code} value={locale.code} lang={locale.code}>
              {locale.name}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

/** Language, theme and the way out. */
function Controls() {
  const { t } = useI18n();
  const theme = useTheme();
  const client = useQueryClient();
  const logout = useMutation({
    mutationFn: () => api("POST", "/auth/logout"),
    onSettled: () => {
      client.clear();
      client.setQueryData(keys.me, null);
      client.setQueryData(keys.setup, { needed: false });
    },
  });
  const dark = theme.resolved === "dark";
  return (
    <div className="flex items-center">
      <LanguageMenu />
      <IconButton
        label={dark ? t("Light theme") : t("Dark theme")}
        icon={dark ? "sun" : "moon"}
        onClick={() => theme.set(dark ? "light" : "dark")}
      />
      <IconButton label={t("Sign out")} icon="logout" onClick={() => logout.mutate()} />
    </div>
  );
}

export function Shell({ user, children }: { user: User; children: ReactNode }) {
  const { t } = useI18n();
  const [location] = useLocation();
  useSampler();
  // The tabs of one server are one page; they bring their own movement.
  const page = location.split("/").slice(0, 3).join("/");
  const home = "rounded-xl outline-none focus-visible:ring-2 focus-visible:ring-ring";

  return (
    <div className="mx-auto flex min-h-dvh w-full max-w-[100rem] flex-col lg:flex-row">
      <aside className="sticky top-0 hidden h-dvh w-72 shrink-0 flex-col gap-6 px-4 py-5 lg:flex">
        <Link href="/" data-icon-trigger className={cn(home, "self-start px-2")}>
          <Brand />
        </Link>
        <nav aria-label={t("Main")} className="grid gap-1">
          <PageLinks group="sidebar-page" />
        </nav>
        <div className="min-h-0 flex-1 overflow-y-auto border-t pt-5">
          <ServerLinks />
        </div>
        <div
          data-gaze
          className="flex items-center justify-between gap-1 rounded-tile bg-sidebar-accent py-2.5 pr-2 pl-3"
        >
          <span className="flex min-w-0 items-center gap-2.5">
            <PlayerHead name={user.username} />
            <span className="truncate text-sm font-medium">{user.username}</span>
          </span>
          <Controls />
        </div>
      </aside>

      <header className="grid gap-2 px-4 pt-3 lg:hidden">
        <div className="flex items-center justify-between">
          <Link href="/" data-icon-trigger className={home}>
            <Brand />
          </Link>
          <Controls />
        </div>
        <nav aria-label={t("Main")} className="-mx-4 flex gap-1 overflow-x-auto px-4">
          <PageLinks group="header-page" />
        </nav>
      </header>

      <main
        key={page}
        className="arrive flex min-w-0 flex-1 flex-col gap-(--frame) px-4 pt-4 pb-10 lg:pt-5 lg:pr-6 lg:pl-2"
      >
        {children}
      </main>
    </div>
  );
}
