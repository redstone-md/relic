import { Tile } from "@/components/common";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
import { useI18n } from "@/lib/i18n";
import type { PropertyGroup, PropertySpec } from "@/lib/properties";
import { cn } from "@/lib/utils";

import { OptionCards } from "./option-cards";
import { isPicture } from "./pixel-art";

export type Group = PropertyGroup | "other";
export type Spec = Omit<PropertySpec, "group"> & { group: Group };

/** Whether each of the choices has a picture; the tile is then as wide as the page. */
export const pictured = ({ kind }: Spec) =>
  kind.type === "choice" && kind.options.every((option) => isPicture(option.value));

export function valid(spec: Spec, value: string): boolean {
  if (spec.kind.type !== "number") return true;
  if (!/^-?\d+$/.test(value.trim())) return false;
  const number = Number(value);
  return number >= spec.kind.min && number <= spec.kind.max;
}

function Control({
  spec,
  value,
  onChange,
}: {
  spec: Spec;
  value: string;
  onChange: (value: string) => void;
}) {
  const { t } = useI18n();
  const label = t(spec.title);
  const locked = spec.managed !== undefined;

  switch (spec.kind.type) {
    case "bool":
      return (
        <Switch
          checked={value === "true"}
          disabled={locked}
          aria-label={label}
          onCheckedChange={(next) => onChange(String(next))}
        />
      );
    case "choice": {
      if (pictured(spec)) {
        return (
          <OptionCards
            label={label}
            options={spec.kind.options}
            value={value}
            onChange={onChange}
          />
        );
      }
      const known = spec.kind.options.some((option) => option.value === value);
      return (
        <Select value={value} disabled={locked} onValueChange={onChange}>
          <SelectTrigger aria-label={label} className="w-full">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {!known && <SelectItem value={value}>{value}</SelectItem>}
            {spec.kind.options.map((option) => (
              <SelectItem key={option.value} value={option.value}>
                {t(option.label)}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      );
    }
    case "number":
      return (
        <Input
          type="number"
          inputMode="numeric"
          min={spec.kind.min}
          max={spec.kind.max}
          value={value}
          disabled={locked}
          aria-label={label}
          aria-invalid={!valid(spec, value)}
          onChange={(event) => onChange(event.target.value)}
          className="font-mono tabular"
        />
      );
    default:
      return (
        <Input
          value={value}
          disabled={locked}
          aria-label={label}
          spellCheck={false}
          onChange={(event) => onChange(event.target.value)}
          className="font-mono"
        />
      );
  }
}

export function PropertyTile({
  spec,
  value,
  changed,
  onChange,
}: {
  spec: Spec;
  value: string;
  changed: boolean;
  onChange: (value: string) => void;
}) {
  const { t } = useI18n();
  const control = <Control spec={spec} value={value} onChange={onChange} />;
  const inline = spec.kind.type === "bool";
  const shown =
    spec.kind.type === "choice"
      ? (spec.kind.options.find((option) => option.value === spec.fallback)?.label ?? spec.fallback)
      : spec.fallback;

  return (
    <Tile
      className={cn(
        "gap-2 p-5",
        pictured(spec) && "col-span-full",
        changed && "ring-2 ring-primary ring-inset",
      )}
    >
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <h3 className="font-medium">{t(spec.title)}</h3>
          <p className="truncate font-mono text-xs text-muted-foreground">{spec.key}</p>
        </div>
        {inline && control}
      </div>
      {spec.text && <p className="text-sm text-muted-foreground">{t(spec.text)}</p>}
      <div className="mt-auto grid gap-2 pt-1">
        {!inline && control}
        {spec.kind.type === "number" && !valid(spec, value) && (
          <p className="text-xs text-destructive">
            {t("A whole number from {min} to {max}", { min: spec.kind.min, max: spec.kind.max })}
          </p>
        )}
        <p className="text-xs text-muted-foreground">
          {spec.managed
            ? t(spec.managed)
            : spec.kind.type === "bool"
              ? t("Default: {value}", { value: spec.fallback === "true" ? t("on") : t("off") })
              : spec.fallback === ""
                ? t("Default: empty")
                : t("Default: {value}", {
                    value: spec.kind.type === "choice" ? t(shown) : shown,
                  })}
        </p>
      </div>
    </Tile>
  );
}
