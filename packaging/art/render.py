"""Renders one picture of a scene with Blender's Cycles.

    pip install bpy==5.3.1 numpy pillow
    python render.py forest wide out/wide_forest.png
    python render.py forest isle out/isle_forest.png
    python export.py out ../../crates/launcher-client/assets/art

A full-size landscape takes minutes; `--preview` is a rough one in seconds.
"""

import argparse

import caves
import islands
import landscapes
import stage

SCENES = {
    "mine": caves.mine,
    "deep": caves.deep,
    "forest": landscapes.forest,
    "desert": landscapes.desert,
    "snow": landscapes.snow,
}
SIZES = {"wide": (1920, 1200), "isle": (1100, 1100)}


def main():
    parser = argparse.ArgumentParser(description="Render a scene of the launcher.")
    parser.add_argument("scene", choices=SCENES)
    parser.add_argument("kind", choices=SIZES)
    parser.add_argument("out")
    parser.add_argument("--preview", action="store_true")
    args = parser.parse_args()

    width, height = SIZES[args.kind]
    samples = 40
    if args.preview:
        width, height, samples = width // 3, height // 3, 12
    stage.reset()
    build = SCENES[args.scene] if args.kind == "wide" else lambda: islands.build(args.scene)
    exposure = build()
    stage.render(width, height, samples, args.out, args.kind == "isle", exposure)


if __name__ == "__main__":
    main()
