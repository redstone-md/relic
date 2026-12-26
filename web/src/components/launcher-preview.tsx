import { useI18n } from "@/lib/i18n";
import { pictureOf } from "@/lib/scenes";
import { useInstances } from "@/lib/queries";
import type { Theme } from "@/lib/types";

/** The launcher's home screen in small, painted with the palette. */
export function LauncherPreview({ theme, name }: { theme: Theme; name: string }) {
  const { t } = useI18n();
  const servers = useInstances().data ?? [];
  const { palette } = theme;
  const first = servers[0];
  const wide = theme.background_url || pictureOf(first ?? { scene: "forest" }, "wide");

  return (
    <div
      aria-hidden
      className="relative flex aspect-16/10 flex-col justify-between overflow-hidden rounded-2xl p-4 text-white shadow-lifted"
      style={{ background: palette.background }}
    >
      <img
        src={wide}
        alt=""
        referrerPolicy="no-referrer"
        className="absolute inset-0 size-full object-cover"
      />
      <div className="absolute inset-0 bg-linear-to-r from-black/60 to-transparent" />
      <div className="absolute inset-0 bg-linear-to-t from-black/70 to-transparent to-60%" />

      <div className="relative flex items-center gap-2">
        {theme.logo_url && (
          <img
            src={theme.logo_url}
            alt=""
            referrerPolicy="no-referrer"
            className="size-5 object-contain"
          />
        )}
        <span className="truncate text-xs font-bold">{name || t("Your server")}</span>
      </div>

      <div className="relative grid gap-3">
        <p className="truncate text-4xl font-black tracking-tight">
          {first?.name ?? t("Your server")}
        </p>
        <div className="flex items-end justify-between gap-3">
          <span
            className="rounded-xl px-9 py-2.5 text-sm font-black"
            style={{ background: palette.accent, color: palette.background }}
          >
            {t("PLAY")}
          </span>
          <span
            className="grid w-44 gap-0.5 rounded-xl border px-3 py-2"
            style={{
              background: palette.surface,
              borderColor: palette.border,
              color: palette.text_primary,
            }}
          >
            <span className="text-[10px]" style={{ color: palette.text_secondary }}>
              {t("News")}
            </span>
            <span className="truncate text-xs font-medium">{t("Season two opens Friday")}</span>
          </span>
        </div>
        {servers.length > 1 && (
          <div className="flex gap-2">
            {servers.slice(0, 4).map((server, index) => (
              <span
                key={server.id}
                className="relative h-12 w-20 overflow-hidden rounded-lg"
                style={index === 0 ? { boxShadow: `0 0 0 2px ${palette.accent}` } : undefined}
              >
                <img
                  src={pictureOf(server, "card")}
                  alt=""
                  referrerPolicy="no-referrer"
                  className="size-full object-cover"
                />
              </span>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
