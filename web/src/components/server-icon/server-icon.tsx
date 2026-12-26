import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { toast } from "sonner";

import { Icon } from "@/components/icon";
import { api, message } from "@/lib/api";
import { useI18n } from "@/lib/i18n";
import { keys } from "@/lib/queries";
import { SCENES } from "@/lib/scenes";
import type { Instance } from "@/lib/types";
import { cn } from "@/lib/utils";

import { IconDialog } from "./icon-dialog";

export const ICON_FILE = "server-icon.png";

/** A PNG from a data URL. Decoded by hand: the panel's policy lets nothing fetch `data:`. */
function png(url: string): Blob {
  const bytes = Uint8Array.from(atob(url.slice(url.indexOf(",") + 1)), (char) =>
    char.charCodeAt(0),
  );
  return new Blob([bytes], { type: "image/png" });
}

/** The picture beside the server, 64 by 64 pixels; a click or a dropped file changes it. */
export function ServerIcon({ instance, icon }: { instance: Instance; icon: string | null }) {
  const { t } = useI18n();
  const client = useQueryClient();
  const [open, setOpen] = useState(false);
  const [file, setFile] = useState<File>();
  const [over, setOver] = useState(false);

  const save = useMutation({
    mutationFn: (next: string | null) => {
      const query = { path: ICON_FILE };
      return next === null
        ? api("DELETE", `/admin/instances/${instance.id}/fs`, { query })
        : api("PUT", `/admin/instances/${instance.id}/fs/content`, { raw: png(next), query });
    },
    onSuccess: (_, next) => {
      setOpen(false);
      if (next !== null) toast.success(t("Icon saved. Players see it after the next start."));
      return client.invalidateQueries({ queryKey: keys.fs(instance.id, "") });
    },
    onError: (error) => toast.error(message(error)),
  });

  const start = (picture?: File) => {
    setFile(picture);
    setOpen(true);
  };

  return (
    <>
      <button
        type="button"
        aria-label={t("Change the icon")}
        title={t("Change the icon")}
        onClick={() => start()}
        onDragOver={(event) => {
          event.preventDefault();
          setOver(true);
        }}
        onDragLeave={() => setOver(false)}
        onDrop={(event) => {
          event.preventDefault();
          setOver(false);
          if (event.dataTransfer.files[0]) start(event.dataTransfer.files[0]);
        }}
        className={cn(
          "group relative size-16 shrink-0 cursor-pointer overflow-hidden outline-none focus-visible:ring-2 focus-visible:ring-white",
          over && "ring-2 ring-primary",
        )}
      >
        {icon ? (
          <img src={icon} alt="" className="size-16 [image-rendering:pixelated]" />
        ) : (
          <span className="grid size-16 place-items-center bg-black/40 text-white/50">
            <Icon name="pickaxe" size={28} />
          </span>
        )}
        <span className="absolute inset-0 grid place-items-center bg-black/60 text-white opacity-0 transition-opacity group-hover:opacity-100 group-focus-visible:opacity-100">
          <Icon name="upload" size={24} />
        </span>
      </button>
      <IconDialog
        open={open}
        busy={save.isPending}
        file={file}
        current={icon}
        scene={SCENES[instance.scene ?? "mine"].wide}
        onClose={() => setOpen(false)}
        onPick={(next) => save.mutate(next)}
      />
    </>
  );
}
