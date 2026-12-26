import { Link } from "wouter";

import { Empty, ErrorNote, Loading } from "@/components/common";
import { Icon } from "@/components/icon";
import { InstanceHeader, type Tab } from "@/components/instance-header";
import { Button } from "@/components/ui/button";
import { useI18n } from "@/lib/i18n";
import { useInstances } from "@/lib/queries";
import { AccessTab } from "@/pages/instance/access";
import { BackupsTab } from "@/pages/instance/backups";
import { ConsoleTab } from "@/pages/instance/console";
import { FilesTab } from "@/pages/instance/files";
import { ModsTab } from "@/pages/instance/mods";
import { OptionsTab } from "@/pages/instance/options";
import { PackTab } from "@/pages/instance/pack";
import { InstanceSettingsTab } from "@/pages/instance/settings";
import { WorldsTab } from "@/pages/instance/worlds";

const TABS: Tab[] = [
  { id: "console", label: "Console", icon: "console" },
  { id: "players", label: "Players", icon: "users" },
  { id: "options", label: "Game rules", icon: "sliders" },
  { id: "worlds", label: "Worlds", icon: "earth" },
  { id: "files", label: "Files", icon: "files" },
  { id: "pack", label: "Modpack", icon: "box" },
  { id: "mods", label: "Catalogue", icon: "mods" },
  { id: "backups", label: "Backups", icon: "backup" },
  { id: "settings", label: "Settings", icon: "settings" },
];

export function InstancePage({ id, tab }: { id: string; tab?: string }) {
  const { t } = useI18n();
  const instances = useInstances();

  if (instances.isPending) return <Loading />;
  if (instances.error) return <ErrorNote error={instances.error} />;
  const instance = instances.data.find((candidate) => candidate.id === id);
  if (!instance) {
    return (
      <Empty icon="server" title={t("No such instance")}>
        <p>{t("Nothing is registered under “{id}”.", { id })}</p>
        <Button asChild variant="outline" className="mt-4">
          <Link href="/">
            <Icon name="back" />
            {t("Back to overview")}
          </Link>
        </Button>
      </Empty>
    );
  }

  const active = TABS.some((entry) => entry.id === tab) ? (tab as string) : "console";
  const { runtime } = instance;

  return (
    <>
      <InstanceHeader instance={instance} tabs={TABS} active={active} />

      {runtime.status === "crashed" && runtime.last_error && <ErrorNote error={runtime.last_error} />}

      <div key={active} className="arrive flex flex-col gap-(--frame)">
        {active === "console" && <ConsoleTab instance={instance} />}
        {active === "players" && <AccessTab instance={instance} />}
        {active === "options" && <OptionsTab instance={instance} />}
        {active === "worlds" && <WorldsTab instance={instance} />}
        {active === "files" && <FilesTab instance={instance} />}
        {active === "pack" && <PackTab instance={instance} />}
        {active === "mods" && <ModsTab instance={instance} />}
        {active === "backups" && <BackupsTab instance={instance} />}
        {active === "settings" && <InstanceSettingsTab instance={instance} />}
      </div>
    </>
  );
}
