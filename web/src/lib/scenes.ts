import deepCard from "@art/deep-card.jpg";
import deep from "@art/deep.jpg";
import desertCard from "@art/desert-card.jpg";
import desert from "@art/desert.jpg";
import forestCard from "@art/forest-card.jpg";
import forest from "@art/forest.jpg";
import mineCard from "@art/mine-card.jpg";
import mine from "@art/mine.jpg";
import snowCard from "@art/snow-card.jpg";
import snow from "@art/snow.jpg";

import type { Instance, Scene } from "@/lib/types";

/** The landscapes a server can stand in front of, as the launcher draws them. */
export const SCENES: Record<Scene, { title: string; wide: string; card: string }> = {
  mine: { title: "Mine shaft", wide: mine, card: mineCard },
  deep: { title: "Crystal cave", wide: deep, card: deepCard },
  forest: { title: "Forest", wide: forest, card: forestCard },
  desert: { title: "Desert", wide: desert, card: desertCard },
  snow: { title: "Snow", wide: snow, card: snowCard },
};

export type Pictured = Pick<Instance, "scene" | "banner_url">;

/** What players see behind a server: its banner, or else its scene. */
export function pictureOf({ banner_url, scene }: Pictured, size: "wide" | "card"): string {
  return banner_url || SCENES[scene ?? "mine"][size];
}
