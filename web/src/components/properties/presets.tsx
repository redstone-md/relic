import { Icon, type IconName } from "@/components/icon";
import { useI18n } from "@/lib/i18n";

/** Only what makes the style: everything else stays as the owner has it. */
const STYLES: { icon: IconName; name: string; text: string; values: Record<string, string> }[] = [
  {
    icon: "users",
    name: "With friends",
    text: "A small closed server",
    values: {
      "white-list": "true",
      "enforce-whitelist": "true",
      "max-players": "10",
      difficulty: "normal",
      gamemode: "survival",
      "spawn-protection": "0",
    },
  },
  {
    icon: "earth",
    name: "Public",
    text: "Open to all, idle players leave",
    values: {
      "white-list": "false",
      "max-players": "50",
      difficulty: "normal",
      "spawn-protection": "16",
      "player-idle-timeout": "15",
      "view-distance": "8",
      "simulation-distance": "6",
    },
  },
  {
    icon: "zap",
    name: "One life",
    text: "Hardcore: death is for good",
    values: {
      hardcore: "true",
      difficulty: "hard",
      gamemode: "survival",
      "force-gamemode": "false",
    },
  },
  {
    icon: "pickaxe",
    name: "Building",
    text: "Creative, with flight and no dangers",
    values: {
      gamemode: "creative",
      "force-gamemode": "true",
      hardcore: "false",
      difficulty: "peaceful",
      "allow-flight": "true",
      "enable-command-block": "true",
      "spawn-protection": "0",
    },
  },
];

/** Ready styles of a server. Choosing one fills the draft and saves nothing. */
export function Presets({
  onPick,
}: {
  onPick: (name: string, values: Record<string, string>) => void;
}) {
  const { t } = useI18n();
  return (
    <ul className="grid grid-cols-2 gap-(--frame) xl:grid-cols-4">
      {STYLES.map((style) => (
        <li key={style.name} className="grid">
          <button
            type="button"
            onClick={() => onPick(t(style.name), style.values)}
            className="flex min-w-0 cursor-pointer items-center gap-3 rounded-tile bg-background p-4 text-left outline-none transition-[background-color,scale] hover:bg-accent focus-visible:ring-3 focus-visible:ring-ring/50 active:scale-[0.98] max-sm:flex-col max-sm:items-start"
          >
            <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-primary/15 text-primary">
              <Icon name={style.icon} size={20} />
            </span>
            <span className="min-w-0">
              <span className="block font-medium">{t(style.name)}</span>
              <span className="block text-xs leading-snug text-muted-foreground">
                {t(style.text)}
              </span>
            </span>
          </button>
        </li>
      ))}
    </ul>
  );
}
