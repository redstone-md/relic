"""The views under the open sky: forest, desert and snow."""

import math

import numpy as np

from parts import *
from stage import *


def add_clouds(seed, y, z, scale, fog=None, color="#ffffff"):
    c = clouds(None, None, (110, 60), z, seed)
    objs = mesh(c, "cloud")
    m = material(0, fog, 0, 1e9, 0.0)
    b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Emission Color"].default_value = (*srgb(color), 1)
    b.inputs["Emission Strength"].default_value = 0.35
    for o in objs:
        o.data.materials.append(m)
        o.location = (120 - 55 * scale, y, z)
        o.scale = (scale, scale, scale * 0.8)


def river(X, Y, a=26, f=95.0, c=118, p=0.6):
    y = np.arange(Y)
    return c + a * np.sin(y / f * 2 * math.pi + p) * np.clip(y / 60, 0.25, 1)


def valley(seed, X=240, Y=300, wide=9, hill=26, far=46, c=118, a=26):
    w = world(X, Y, 130, seed)
    xs = np.arange(X)[:, None]
    ys = np.arange(Y)[None]
    mid = river(X, Y, a=a, c=c)[None]
    d = np.abs(xs - mid)
    n = w.n(X, Y, 46)
    n2 = w.n(X, Y, 15, 3)
    side = np.clip((d - wide) / 70, 0, 1) ** 1.25
    h = (
        9
        + (d > wide) * 1.5
        + side * hill * (0.35 + 1.3 * n)
        + n2 * 4 * np.clip((d - wide) / 14, 0, 1)
    )
    m = np.clip((ys - 190) / 90, 0, 1)
    ridge = 1 - np.abs(2 * w.n(X, Y, 60, 5) - 1)
    h += m**1.4 * far * ridge * (0.35 + np.clip(d / 50, 0, 1) * 0.75)
    h = np.where(d <= wide, 7 - 2 * np.clip(1 - d / wide, 0, 1) * 2, h)
    return w, np.floor(h).astype(int), d


def water(w, H, lvl=9):
    for x, y in np.argwhere(H < lvl):
        w.g[x, y, H[x, y] + 1 : lvl + 1] = w.names["water"]


def scatter(w, H, d, n, lo, hi, fn, y0=8, y1=285, gap=4, avoid=()):
    used = []
    for _ in range(n * 6):
        x, y = w.r.randint(4, H.shape[0] - 5), w.r.randint(y0, y1)
        if (
            not (lo < d[x, y] < hi)
            or any(abs(x - a) < gap and abs(y - b) < gap for a, b in used)
            or any(abs(x - a) < r and abs(y - b) < r for a, b, r in avoid)
        ):
            continue
        used.append((x, y))
        fn(x, y, int(H[x, y]) + 1)
        if len(used) >= n:
            break


def flat(H, x, y, a, b, z=None):
    z = z or int(np.median(H[x - 2 : x + a + 3, y - 2 : y + b + 3]))
    H[x - 2 : x + a + 3, y - 3 : y + b + 3] = z
    return z


def forest():
    w, H, d = valley(7)
    hx, hy = 156, 62
    z = flat(H, hx, hy, 10, 11)
    n = w.n(240, 300, 9, 2)
    terrain(
        w,
        H,
        lambda x, y, h: (
            "sand"
            if d[x, y] < 11
            else "stone"
            if h > 52
            else ("grass2" if n[x, y] > 0.55 else "grass")
        ),
        "dirt",
        "stone",
    )
    water(w, H)
    house(w, hx, hy, z + 1, 10, 11, 5, "roof")
    lantern(w, hx - 3, hy - 3, z + 1)
    lantern(w, hx + 13, hy - 3, z + 1)
    av = [(hx + 5, hy + 4, 13), (120, 0, 26)]
    scatter(
        w,
        H,
        d,
        170,
        14,
        200,
        lambda x, y, zz: (
            oak(
                w,
                x,
                y,
                zz,
                w.r.randint(4, 7),
                w.r.randint(3, 4),
                ("leaf3", "leaf4") if w.r.random() < 0.13 else ("leaf", "leaf2"),
            )
            if zz < 44
            else pine(w, x, y, zz, w.r.randint(9, 14))
        ),
        avoid=av,
        gap=6,
    )
    bx = int(river(240, 300)[88])  # bridge
    for x in range(bx - 13, bx + 14):
        for y in range(87, 91):
            w.set(x, y, 11 + max(0, 2 - abs(x - bx) // 5), "plank2")
        for y in (87, 90):
            w.set(x, y, 12 + max(0, 2 - abs(x - bx) // 5), "log2") if x % 3 == 0 else None
    finish(
        mesh(w) + meadow(w, 9000, ((40, 200), (2, 110)), ("grass", "grass2")),
        ("#f9d9a0", 0.9),
        80,
        340,
    )
    add_clouds(3, 250, 92, 1.9, None, "#ffe3bf")
    sky(
        [(0, "#fbd9a0"), (0.12, "#fbe3b8"), (0.28, "#9fd0e6"), (0.5, "#4c9fdb"), (1, "#2f74bd")],
        0.9,
    )
    sun(17, 116, "#ffc682", 8)
    camera((120, -20, 33), (125, 100, 23), 24)
    return 0.55


def desert():
    w, H, d = valley(21, wide=8, hill=10, far=8, c=104, a=20)
    n = w.n(240, 300, 40, 3)
    H = np.where(
        d > 8,
        (
            10
            + np.clip((d - 8) / 60, 0, 1) * 12 * n
            + 4
            * np.abs(np.sin((np.arange(240)[:, None] + np.arange(300)[None] * 0.45) / 13 + n * 5))
        ).astype(int),
        H,
    )
    top = H.copy()

    def mesa(cx, cy, rx, ry, h):
        for x in range(240):
            for y in range(300):
                q = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 + (n[x, y] - 0.5) * 0.7
                if q < 1:
                    top[x, y] = max(top[x, y], int(H[x, y] + h * min(1, (1 - q) * 5) // 1))

    mesa(196, 150, 34, 30, 44)
    mesa(160, 220, 26, 22, 34)
    mesa(30, 190, 34, 34, 40)
    mesa(88, 262, 30, 20, 30)
    mesa(214, 84, 14, 15, 20)
    z = flat(top, 140, 58, 9, 10)
    terrain(w, H, "sand", "sand2", "sand2")
    water(w, H)
    band = ["red", "red2", "red3", "red", "sand2", "red2"]
    for x, y in np.argwhere(top > H):
        for k in range(H[x, y] + 1, top[x, y] + 1):
            w.g[x, y, k] = w.names[band[(k // 3) % 6]]
    # arch through the great mesa
    for x in range(186, 200):
        for y in range(100, 200):
            for k in range(0, 24):
                if ((x - 192) / 7) ** 2 + (k / 24) ** 2 < 1:
                    w.set(x, y, int(H[x, y]) + 1 + k, None)
    house(w, 140, 58, z + 1, 9, 10, 4, "roof2", "sand2")
    lantern(w, 137, 55, z + 1)
    lantern(w, 152, 55, z + 1)

    def cact(x, y, zz):
        if top[x, y] > H[x, y]:
            return
        h = w.r.randint(3, 6)
        w.box((x, y, zz), (x, y, zz + h), "cactus")
        for s in (-1, 1):
            if w.r.random() < 0.7:
                w.set(x + s, y, zz + 2, "cactus")
                w.box((x + 2 * s, y, zz + 2), (x + 2 * s, y, zz + 3 + w.r.randint(0, 1)), "cactus")

    scatter(w, H, d, 60, 16, 200, cact, gap=8, avoid=[(145, 60, 12)])

    def palm(x, y, zz):
        if top[x, y] > H[x, y]:
            return
        h = w.r.randint(7, 10)
        w.box((x, y, zz), (x, y, zz + h), "log")
        for a in range(8):
            for r in range(1, 6):
                w.set(
                    round(x + math.cos(a * 0.785) * r),
                    round(y + math.sin(a * 0.785) * r),
                    zz + h + 1 - (r * r) // 12,
                    "leaf" if a % 2 else "leaf2",
                )

    scatter(w, H, d, 26, 9, 14, palm, gap=7, avoid=[(120, 0, 20)])
    finish(mesh(w), ("#ffcf9a", 0.9), 70, 350)
    add_clouds(8, 260, 104, 1.8, None, "#ffcfa6")
    sky(
        [(0, "#ffb877"), (0.12, "#ffcf9b"), (0.24, "#f4c2ae"), (0.42, "#8db4d8"), (1, "#4079b8")],
        0.95,
    )
    sun(16, 114, "#ffb56e", 8)
    camera((120, -16, 30), (128, 100, 24), 26)
    return 0.5


def snow():
    w, H, d = valley(33, wide=15, hill=30, far=60, c=106, a=18)
    hx, hy = 150, 60
    z = flat(H, hx, hy, 11, 11)
    terrain(w, H, lambda x, y, h: "snow", "snow", "stone2")
    gx, gy = np.gradient(H.astype(float))
    steep = np.hypot(gx, gy) > 1.7
    for x, y in np.argwhere(steep):
        w.g[x, y, max(H[x, y] - 6, 0) : H[x, y]] = w.names["stone2"]
        w.g[x, y, H[x, y]] = w.names["stone"] if w.r.random() < 0.55 else w.names["snow"]
    for x, y in np.argwhere(H < 9):
        w.g[x, y, H[x, y] + 1 : 9] = w.names["ice"]
    house(w, hx, hy, z + 1, 11, 11, 5, "roof2", "plank2", snow=True)
    lantern(w, hx - 3, hy - 3, z + 1)
    lantern(w, hx + 14, hy - 3, z + 1)
    for i, (x, y) in enumerate([(138, 20), (143, 34), (147, 46)]):
        lantern(w, x, y, w.top(x, y) + 1)
    scatter(
        w,
        H,
        d,
        210,
        18,
        200,
        lambda x, y, zz: pine(w, x, y, zz, w.r.randint(9, 16), 0.75) if zz < 60 else None,
        gap=5,
        avoid=[(hx + 5, hy + 4, 13), (120, 0, 26)],
    )
    finish(mesh(w), ("#8fa6dc", 0.86), 80, 340)
    sky(
        [(0, "#f3b9b0"), (0.1, "#d9b4cf"), (0.24, "#8f9bd6"), (0.55, "#3f539e"), (1, "#1f2a63")],
        0.75,
    )
    sun(9, 112, "#ff9f86", 5)
    for x, y in [(hx - 3, hy - 4), (hx + 14, hy - 4), (138, 19), (143, 33), (147, 45)]:
        lamp(
            x,
            y - 0.6,
            w.top(int(x), int(y) + 1) + 0.5
            if False
            else z + 5.5
            if y > 50
            else w.top(int(x), int(y) + 1) + 0.4,
            "#ffb765",
            900,
        )
    camera((120, -16, 30), (124, 100, 24), 26)
    return 0.35
