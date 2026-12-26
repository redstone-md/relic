import { Link } from "wouter";

import { Empty, ErrorNote, Loading, PageHeader } from "@/components/common";
import { Icon } from "@/components/icon";
import { InstanceCard } from "@/components/instance-card";
import { Reading } from "@/components/reading";
import { Button } from "@/components/ui/button";
import { bytes } from "@/lib/format";
import { useSamples } from "@/lib/history";
import { useI18n } from "@/lib/i18n";
import { useInstances, useSettings, useSystem, useUsers } from "@/lib/queries";

export function Dashboard() {
  const instances = useInstances();
  const system = useSystem();
  const users = useUsers();
  const settings = useSettings();
  const samples = useSamples();
  const { t, plural } = useI18n();

  if (instances.isPending) return <Loading />;
  if (instances.error) return <ErrorNote error={instances.error} />;

  const list = instances.data;
  const running = list.filter((instance) => instance.runtime.status === "running");
  const online = new Set(running.flatMap((instance) => instance.runtime.players)).size;
  const seats = running.reduce((sum, instance) => sum + instance.runtime.players_max, 0);
  const host = settings.data?.public_host || window.location.hostname;
  const usage = new Map(system.data?.instances.map((entry) => [entry.id, entry.memory_bytes]));
  const accounts = users.data?.length;

  return (
    <>
      <PageHeader
        title={settings.data?.server_name || t("Instances")}
        description={
          settings.data?.public_host
            ? t("Players connect to {host}", { host: settings.data.public_host })
            : t("Set a public address in Settings so launchers can find this server.")
        }
        actions={
          <Button asChild>
            <Link href="/instances/new">
              <Icon name="plus" />
              {t("New instance")}
            </Link>
          </Button>
        }
      />

      <section aria-label={t("Host")} className="grid grid-cols-2 gap-(--frame) max-md:*:first:col-span-2 md:grid-cols-3">
        <Reading
          icon="users"
          label={t("Players online")}
          value={String(online)}
          note={
            accounts !== undefined && (
              <Link href="/players" className="underline-offset-4 hover:underline">
                {accounts} {plural(accounts, "account", "accounts")}
              </Link>
            )
          }
          values={samples.map((sample) =>
            Object.values(sample.players).reduce((sum, count) => sum + count, 0),
          )}
          max={Math.max(seats, 1)}
        />
        <Reading
          icon="cpu"
          label={t("Processor")}
          value={system.data ? `${system.data.cpu_percent.toFixed(0)}%` : "—"}
          values={samples.map((sample) => sample.cpu)}
          max={100}
        />
        <Reading
          icon="gauge"
          label={t("Memory")}
          value={system.data ? bytes(system.data.memory_used) : "—"}
          note={system.data && t("of {size}", { size: bytes(system.data.memory_total) })}
          values={samples.map((sample) => sample.memory)}
          max={100}
        />
      </section>

      {list.length > 0 ? (
        <ul className="grid gap-(--frame) md:grid-cols-2 2xl:grid-cols-3">
          {list.map((instance) => (
            <InstanceCard
              key={instance.id}
              instance={instance}
              host={host}
              memory={usage.get(instance.id)}
            />
          ))}
        </ul>
      ) : (
        <Empty icon="server" title={t("No instances yet")}>
          <p>{t("An instance is one Minecraft server with its own modpack, world and port.")}</p>
          <Button asChild className="mt-4">
            <Link href="/instances/new">
              <Icon name="plus" />
              {t("Create the first one")}
            </Link>
          </Button>
        </Empty>
      )}
    </>
  );
}
