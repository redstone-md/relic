import { useQueryClient } from "@tanstack/react-query";
import { type ReactNode, useMemo, useState } from "react";
import { toast } from "sonner";

import { ActionButton, ErrorNote, Help, Loading } from "@/components/common";
import { Icon } from "@/components/icon";
import { ServerEntry } from "@/components/motd/server-entry";
import { Distances, type DistanceSetting } from "@/components/properties/distances";
import { Presets } from "@/components/properties/presets";
import {
  type Group,
  pictured,
  PropertyTile,
  type Spec,
  valid,
} from "@/components/properties/property-tile";
import { PROPERTIES_FILE, useSaveProperties } from "@/components/properties/use-save-properties";
import { ICON_FILE } from "@/components/server-icon/server-icon";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { contentUrl, parseProperties, useText } from "@/lib/fs";
import { useI18n } from "@/lib/i18n";
import { GROUP_NAMES, MOTD_KEY, PROPERTIES, type PropertyGroup } from "@/lib/properties";
import { keys, useFolder, useMe, usePower } from "@/lib/queries";
import type { Instance } from "@/lib/types";
import { cn } from "@/lib/utils";

/** Shown together on a tile of their own. */
const DISTANCES = ["view-distance", "simulation-distance"];

function FilterButton({
  active,
  onClick,
  children,
}: {
  active: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-pressed={active}
      onClick={onClick}
      className={cn(
        "h-8 cursor-pointer px-3 text-sm whitespace-nowrap text-muted-foreground outline-none transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring",
        active && "rounded-lg bg-secondary text-foreground",
      )}
    >
      {children}
    </button>
  );
}

export function OptionsTab({ instance }: { instance: Instance }) {
  const { t, plural } = useI18n();
  const client = useQueryClient();
  const me = useMe();
  const file = useText(instance.id, PROPERTIES_FILE);
  const root = useFolder(instance.id, "");
  const power = usePower(instance.id);
  const [draft, setDraft] = useState<Map<string, string>>(new Map());
  const [search, setSearch] = useState("");
  const [group, setGroup] = useState<Group | "all">("all");

  const stored = useMemo(() => parseProperties(file.data), [file.data]);

  /** Everything the page can show: the known settings, then whatever else the file has. */
  const specs = useMemo(() => {
    const known = new Set(PROPERTIES.map((spec) => spec.key));
    const extra: Spec[] = [...stored.keys()]
      .filter((key) => !known.has(key) && key !== MOTD_KEY)
      .sort()
      .map((key) => ({
        key,
        group: "other" as const,
        title: key,
        text: "",
        fallback: "",
        kind: { type: "text" as const },
      }));
    return [...(PROPERTIES as Spec[]), ...extra];
  }, [stored]);

  const save = useSaveProperties(instance.id, () => {
    setDraft(new Map());
    return client.invalidateQueries({ queryKey: keys.fsText(instance.id, PROPERTIES_FILE) });
  });

  if (file.isPending) return <Loading />;
  if (file.error) return <ErrorNote error={file.error} />;

  const current = (key: string, fallback: string) => draft.get(key) ?? stored.get(key) ?? fallback;
  const change = (key: string, fallback: string) => (value: string) =>
    setDraft((before) => {
      const next = new Map(before);
      if (value === (stored.get(key) ?? fallback)) next.delete(key);
      else next.set(key, value);
      return next;
    });

  /** A setting of the distances tile. */
  const distance = (key: string): DistanceSetting => {
    const { title, text, fallback } = PROPERTIES.find((spec) => spec.key === key)!;
    return { title, text, value: current(key, fallback), onChange: change(key, fallback) };
  };

  const pick = (name: string, values: Record<string, string>) => {
    let count = 0;
    for (const [key, value] of Object.entries(values)) {
      const fallback = PROPERTIES.find((spec) => spec.key === key)?.fallback ?? "";
      if (current(key, fallback) === value) continue;
      change(key, fallback)(value);
      count += 1;
    }
    if (count === 0) toast.info(t("The server is already set up like this"));
    else {
      toast.success(
        plural(count, "{name}: {count} setting filled in", "{name}: {count} settings filled in", {
          name,
        }),
      );
    }
  };

  const entry = root.data?.find((item) => item.name === ICON_FILE && !item.dir);
  const icon = entry ? `${contentUrl(instance.id, ICON_FILE)}&v=${entry.modified}` : null;

  const needle = search.trim().toLowerCase();
  const shown = specs.filter(
    (spec) =>
      (group === "all" || spec.group === group) &&
      (needle === "" ||
        spec.key.includes(needle) ||
        t(spec.title).toLowerCase().includes(needle) ||
        (spec.text !== "" && t(spec.text).toLowerCase().includes(needle))),
  );
  const groups: Group[] = [
    ...(Object.keys(GROUP_NAMES) as PropertyGroup[]),
    ...(specs.some((spec) => spec.group === "other") ? (["other"] as const) : []),
  ];
  const groupName = (id: Group) => (id === "other" ? t("Other") : t(GROUP_NAMES[id]));

  const broken = specs.some((spec) => draft.has(spec.key) && !valid(spec, draft.get(spec.key)!));
  const running = instance.runtime.status === "running";

  const submit = (restart: boolean) =>
    save.mutate(draft, {
      onSuccess: () => {
        if (restart) power.mutate("restart");
        else {
          toast.success(running ? t("Saved. The server reads it at the next start.") : t("Saved"));
        }
      },
    });

  return (
    <>
      <ServerEntry
        instance={instance}
        icon={icon}
        value={current(MOTD_KEY, "A Minecraft Server")}
        slots={current("max-players", "20")}
        listed={current("enable-status", "true") === "true"}
        onChange={change(MOTD_KEY, "A Minecraft Server")}
      />

      <section className="grid gap-(--frame)">
        <div className="px-1 pt-3">
          <h2 className="text-xl font-bold">{t("Ready styles")}</h2>
          <p className="text-sm text-muted-foreground">
            {t("Each changes several settings at once. Nothing is written until you save.")}
          </p>
        </div>
        <Presets onPick={pick} />
      </section>

      <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 rounded-tile bg-background px-5 py-4">
        <div className="relative w-full max-w-xs">
          <Icon
            name="search"
            className="pointer-events-none absolute top-1/2 left-3.5 -translate-y-1/2 text-muted-foreground"
          />
          <Input
            type="search"
            value={search}
            placeholder={t("Search settings")}
            aria-label={t("Search settings")}
            onChange={(event) => setSearch(event.target.value)}
            className="pl-10"
          />
        </div>
        <div className="flex flex-wrap gap-1">
          <FilterButton active={group === "all"} onClick={() => setGroup("all")}>
            {t("All")}
          </FilterButton>
          {groups.map((id) => (
            <FilterButton key={id} active={group === id} onClick={() => setGroup(id)}>
              {groupName(id)}
            </FilterButton>
          ))}
        </div>
      </div>

      {file.data === null && (
        <p className="rounded-tile bg-background px-5 py-4 text-sm text-muted-foreground">
          {t(
            "The server has not started yet, so it has no settings file. What you save here is what it starts with.",
          )}
        </p>
      )}

      {shown.length === 0 ? (
        <p className="rounded-tile bg-background px-5 py-10 text-center text-sm text-muted-foreground">
          {t("No setting matches “{query}”", { query: search.trim() })}
        </p>
      ) : (
        groups
          .filter((id) => shown.some((spec) => spec.group === id))
          .map((id) => (
            <section key={id} className="grid gap-(--frame)">
              <h2 className="px-1 pt-4 text-xl font-bold">{groupName(id)}</h2>
              <div className="grid gap-(--frame) sm:grid-cols-2 xl:grid-cols-3 2xl:grid-cols-4">
                {shown.some((spec) => spec.group === id && DISTANCES.includes(spec.key)) && (
                  <Distances
                    view={distance("view-distance")}
                    simulation={distance("simulation-distance")}
                    slots={Math.max(1, Number(current("max-players", "20")) || 1)}
                    player={instance.runtime.players[0] ?? me.data?.username ?? "Steve"}
                    changed={DISTANCES.some((key) => draft.has(key))}
                  />
                )}
                {shown
                  .filter((spec) => spec.group === id && !DISTANCES.includes(spec.key))
                  // Wide tiles first, so that the rest fills its rows.
                  .sort((a, b) => Number(pictured(b)) - Number(pictured(a)))
                  .map((spec) => (
                    <PropertyTile
                      key={spec.key}
                      spec={spec}
                      value={current(spec.key, spec.fallback)}
                      changed={draft.has(spec.key)}
                      onChange={change(spec.key, spec.fallback)}
                    />
                  ))}
              </div>
            </section>
          ))
      )}

      <div
        className={cn(
          "flex flex-wrap items-center justify-between gap-3 rounded-tile border bg-popover px-5 py-3",
          draft.size > 0 && "sticky bottom-3 z-10 shadow-lifted",
        )}
      >
        <p className="text-sm text-muted-foreground">
          {draft.size === 0
            ? t("No unsaved changes")
            : plural(draft.size, "{count} unsaved change", "{count} unsaved changes")}
          {broken && (
            <span className="ml-2 text-destructive">{t("Fix the marked values first")}</span>
          )}
        </p>
        <div className="flex flex-wrap gap-2">
          <Button variant="ghost" disabled={draft.size === 0} onClick={() => setDraft(new Map())}>
            {t("Discard")}
          </Button>
          <ActionButton
            icon="check"
            variant={running ? "secondary" : "default"}
            busy={save.isPending}
            disabled={draft.size === 0 || broken}
            onClick={() => submit(false)}
          >
            {t("Save")}
          </ActionButton>
          {running && (
            <ActionButton
              icon="restart"
              busy={save.isPending || power.isPending}
              disabled={draft.size === 0 || broken}
              onClick={() => submit(true)}
            >
              {t("Save and restart")}
            </ActionButton>
          )}
        </div>
      </div>

      <Help>
        <p>
          {t(
            "These are the settings of server.properties. The server reads the file only when it starts, so a change made while it runs waits for a restart.",
          )}
        </p>
        <p>
          {t(
            "Only the settings you change are rewritten; everything else in the file stays as it was. Settings that mods add appear under Other.",
          )}
        </p>
      </Help>
    </>
  );
}
