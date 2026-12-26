"""Makes the pictures the launcher ships from full-size renders."""

import pathlib
import sys

from PIL import Image, ImageEnhance, ImageFilter

# Saturation, contrast, brightness, and how much warmer than rendered.
GRADE = {
    "mine": (1.15, 1.05, 1.08, 0.0),
    "deep": (1.1, 1.05, 1.12, 0.0),
    "forest": (1.22, 1.06, 1.06, 0.02),
    "desert": (1.25, 1.06, 1.06, 0.04),
    "snow": (1.15, 1.05, 1.08, 0.0),
}


def graded(picture, scene):
    saturation, contrast, brightness, warmth = GRADE[scene]
    for enhance, by in (
        (ImageEnhance.Color, saturation),
        (ImageEnhance.Contrast, contrast),
        (ImageEnhance.Brightness, brightness),
    ):
        picture = enhance(picture).enhance(by)
    red, green, blue = picture.split()
    red = red.point(lambda v: min(255, int(v * (1 + warmth))))
    blue = blue.point(lambda v: int(v * (1 - warmth)))
    return Image.merge("RGB", (red, green, blue))


source, target = map(pathlib.Path, sys.argv[1:3])
target.mkdir(parents=True, exist_ok=True)
for scene in ("mine", "deep", "forest", "desert", "snow"):
    wide = Image.open(source / f"wide_{scene}.png").convert("RGB")
    wide = graded(wide, scene)
    wide.save(target / f"{scene}.jpg", quality=86, optimize=True, progressive=False)
    wide.resize((480, 300), Image.LANCZOS).save(
        target / f"{scene}-card.jpg", quality=84, optimize=True
    )
    haze = wide.resize((320, 200), Image.LANCZOS).filter(ImageFilter.GaussianBlur(12))
    ImageEnhance.Color(haze).enhance(1.15).save(
        target / f"{scene}-haze.jpg", quality=88, optimize=True
    )
    isle = Image.open(source / f"isle_{scene}.png").convert("RGBA")
    isle.save(target / f"{scene}-isle.webp", quality=86, alpha_quality=92, method=6)
