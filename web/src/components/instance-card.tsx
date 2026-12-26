import { Link } from "wouter";

import { HeadRow } from "@/components/head/player-head";
import { Picture } from "@/components/picture";
import { PowerControls } from "@/components/power";
import { ON_PICTURE, StatusChip } from "@/components/status";
import { bytes, LOADER_NAMES, since } from "@/lib/format";
import { useI18n } from "@/lib/i18n";
import type { Instance } from "@/lib/types";
import { cn } from "@/lib/utils";

/** One server as its landscape: how it is doing, and the switch to turn it. */
export function InstanceCard({
  instance,
  host,
  memory,
}: {
  instance: Instance;
  host: string;
  /** Bytes it holds right now. */
  memory?: number;
}) {
  const { t } = useI18n();
  const { status, players, players_max, started_at, last_error } = instance.runtime;
  const running = status === "running";
  const facts = [
    `${LOADER_NAMES[instance.loader.type]} ${instance.minecraft_version}`,
    memory && `${bytes(memory)} / ${bytes(instance.memory_mb * 1048576)}`,
    running && started_at && since(started_at),
  ].filter(Boolean);

  return (
    <li
      data-gaze
      className="group relative flex min-h-72 flex-col justify-between overflow-hidden rounded-3xl bg-black text-white transition-[transform,box-shadow] duration-300 ease-out hover:-translate-y-1 hover:shadow-lifted has-[a:focus-visible]:ring-3 has-[a:focus-visible]:ring-ring"
    >
      <div className="absolute inset-0">
        <Picture
          of={instance}
          size="wide"
          className={cn(
            "transition-[transform,filter] duration-700 ease-out group-hover:scale-104",
            // A server that is down is a place without light.
            !running && "brightness-60 saturate-70",
          )}
        />
        <div className="absolute inset-0 bg-linear-to-t from-black/85 via-black/25 to-black/20" />
      </div>

      <div className="relative z-10 flex items-start justify-between gap-3 p-5">
        <StatusChip status={status}>
          {running && t("{online} of {max} playing", { online: players.length, max: players_max })}
        </StatusChip>
        <div className="dark">
          <PowerControls instance={instance} compact />
        </div>
      </div>

      <div className="relative grid gap-3 p-5">
        <div className="min-w-0">
          <Link
            href={`/instances/${instance.id}`}
            className="block truncate text-3xl leading-10 font-black tracking-tight outline-none after:absolute after:-top-72 after:right-0 after:bottom-0 after:left-0"
          >
            {instance.name}
          </Link>
          <p
            className={cn(
              "truncate text-sm",
              status === "crashed" && last_error ? "text-red-300" : "font-mono text-white/75",
            )}
          >
            {status === "crashed" && last_error ? last_error : `${host}:${instance.port}`}
          </p>
        </div>
        <HeadRow names={players} />
        <p className="flex flex-wrap gap-1.5">
          {facts.map((fact) => (
            <span key={String(fact)} className={cn(ON_PICTURE, "tabular")}>
              {fact}
            </span>
          ))}
        </p>
      </div>
    </li>
  );
}
