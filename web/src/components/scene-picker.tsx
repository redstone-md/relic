import { Icon } from "@/components/icon";
import { useI18n } from "@/lib/i18n";
import { SCENES } from "@/lib/scenes";
import type { Scene } from "@/lib/types";
import { cn } from "@/lib/utils";

/** The launcher's landscapes, shown rather than named. */
export function ScenePicker({
  value,
  onChange,
  covered,
}: {
  value: Scene;
  onChange: (scene: Scene) => void;
  /** Whether a banner stands in front of the scene. */
  covered: boolean;
}) {
  const { t } = useI18n();
  return (
    <fieldset className="grid gap-2">
      <legend className="mb-2 text-sm font-medium">{t("Built-in scene")}</legend>
      <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
        {Object.entries(SCENES).map(([id, scene]) => {
          const chosen = id === value;
          return (
            <label
              key={id}
              className={cn(
                "group relative aspect-16/10 cursor-pointer overflow-hidden rounded-xl ring-primary ring-offset-2 ring-offset-background transition-shadow has-focus-visible:ring-2",
                chosen && "ring-2",
              )}
            >
              <input
                type="radio"
                name="scene"
                value={id}
                checked={chosen}
                onChange={() => onChange(id as Scene)}
                className="sr-only"
              />
              <img
                src={scene.card}
                alt=""
                className="size-full object-cover transition-transform duration-500 ease-out group-hover:scale-106"
              />
              <span className="absolute inset-x-0 bottom-0 bg-linear-to-t from-black/75 to-transparent px-3 pt-6 pb-2 text-xs font-medium text-white">
                {t(scene.title)}
              </span>
              {chosen && (
                <span className="absolute top-2 right-2 grid size-6 place-items-center rounded-full bg-primary text-primary-foreground">
                  <Icon name="check" size={14} appear />
                </span>
              )}
            </label>
          );
        })}
      </div>
      <p className="text-xs text-muted-foreground">
        {covered
          ? t("The banner below is shown instead. Remove it to see the scene.")
          : t("Shown when there is no banner.")}
      </p>
    </fieldset>
  );
}
