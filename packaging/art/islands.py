"""One floating island per scene, cut out on transparency."""

import math

import numpy as np

from parts import *
from stage import *


def ground(w, R, top, cover, under, base, seed, bump=2.2, hole=None):
    c = w.g.shape[0] // 2
    n = w.n(2 * c, 2 * c, 12, 3)
    n2 = w.n(2 * c, 2 * c, 7, 3)
    H = np.full((2 * c, 2 * c), -1)
    for x in range(2 * c):
        for y in range(2 * c):
            d = math.hypot(x - c, y - c)
            e = R * (0.86 + 0.28 * n[x, y])
            if d > e:
                continue
            h = top + int((n2[x, y] - 0.4) * bump * 2 * min(1, (e - d) / 5) + 0.5)
            if hole and hole(x - c, y - c):
                h = top - 2
            dep = int((1 - (d / e) ** 1.5) * R * 1.05 * (0.6 + 0.8 * n2[x, y])) + 2
            H[x, y] = h
            w.g[x, y, top - dep : h - 2] = w.names[base]
            w.g[x, y, max(h - 2, 0) : h] = w.names[under]
            w.g[x, y, h] = w.names[cover]
            if w.r.random() < 0.06:
                w.g[x, y, max(top - dep - w.r.randint(1, 4), 0) : top - dep] = w.names[base]
            for k in range(top - dep, h - 3):
                if w.r.random() < 0.22:
                    w.g[x, y, k] = w.names[
                        "stone2" if base == "stone" else "dark" if base == "stone2" else base
                    ]
    return H, c


def build(name):
    w = world(64, 64, 70, {"forest": 3, "desert": 5, "snow": 9, "mine": 13, "deep": 17}[name])
    T = 30
    extra = []
    g = lambda x, y: w.top(c + x, c + y) + 1
    if name in ("forest", "snow"):

        def pond(x, y):
            return (x + 9) ** 2 / 42 + (y + 11) ** 2 / 30 < 1

        H, c = ground(
            w,
            23,
            T,
            "grass" if name == "forest" else "snow",
            "dirt" if name == "forest" else "snow",
            "stone",
            1,
            hole=pond,
        )
        for x, y in np.argwhere(H == T - 2):
            if pond(x - c, y - c):
                w.g[x, y, T - 1 : T + (name == "snow")] = w.names[
                    "water" if name == "forest" else "ice"
                ]
                w.g[x, y, T - 2] = w.names["sand"]
        w.box((c + 1, c - 2, T - 1), (c + 12, c + 10, T), "stone2")
        w.box((c + 1, c - 2, T + 1), (c + 12, c + 10, T + 14), None)
        house(
            w,
            c + 2,
            c - 1,
            T + 1,
            9,
            9,
            4,
            "roof" if name == "forest" else "roof2",
            "plank" if name == "forest" else "plank2",
            snow=name == "snow",
        )
        lantern(w, c, c - 5, g(0, -5))
        for y in range(-20, -1):
            for x in (6, 7):
                if H[c + x, c + y] > 0:
                    w.set(c + x, c + y, w.top(c + x, c + y), "path")
        if name == "forest":
            for x, y, h, r, l in [
                (-12, 6, 6, 4, 0),
                (-4, 14, 7, 4, 0),
                (16, 2, 5, 3, 1),
                (-16, -2, 4, 3, 1),
                (9, 15, 5, 3, 0),
            ]:
                oak(w, c + x, c + y, g(x, y), h, r, ("leaf3", "leaf4") if l else ("leaf", "leaf2"))
            extra = meadow(w, 900, ((c - 24, c + 24), (c - 24, c + 24)), ("grass",))
        else:
            for x, y, h in [
                (-13, 5, 13),
                (-5, 13, 16),
                (17, 3, 10),
                (-17, -3, 9),
                (8, 16, 12),
                (15, -9, 8),
            ]:
                pine(w, c + x, c + y, g(x, y), h, 0.8)
        for q in range(10, 17):
            w.box((c - 9, c - q - 6, T), (c - 8, c - q - 6, T), "plank2")
    if name == "desert":

        def oasis(x, y):
            return (x + 8) ** 2 / 50 + (y + 9) ** 2 / 34 < 1

        H, c = ground(w, 23, T, "sand", "sand2", "red", 1, hole=oasis)
        band = ["red", "red2", "red3", "red", "sand2", "red2"]
        for x, y in np.argwhere(H > 0):
            for k in range(0, T - 3):
                if w.g[x, y, k]:
                    w.g[x, y, k] = w.names[band[(k // 2) % 6]]
            if oasis(x - c, y - c) and H[x, y] == T - 2:
                w.g[x, y, T - 1 : T] = w.names["water"]
        n = w.n(64, 64, 8, 2)
        for x in range(-6, 20):
            for y in range(1, 20):
                q = ((x - 7) / 11) ** 2 + ((y - 10) / 8) ** 2 + (n[c + x, c + y] - 0.5) * 0.6
                if q < 1 and H[c + x, c + y] > 0:
                    for k in range(T + 1, T + 1 + int(15 * min(1, (1 - q) * 3.2))):
                        w.set(c + x, c + y, k, band[(k // 2) % 6])
        for x in range(0, 7):
            for y in range(0, 22):
                for k in range(0, 11):
                    if ((x - 3) / 3.4) ** 2 + (k / 10) ** 2 < 1:
                        w.set(c + x, c + y, T + 1 + k, None)
        for x, y, h in [(-15, -3, 9), (-3, -16, 7), (-13, -15, 8)]:
            z = g(x, y)
            w.box((c + x, c + y, z), (c + x, c + y, z + h), "log")
            for a in range(8):
                for r in range(1, 6):
                    w.set(
                        round(c + x + math.cos(a * 0.785) * r),
                        round(c + y + math.sin(a * 0.785) * r),
                        z + h + 1 - (r * r) // 12,
                        "leaf" if a % 2 else "leaf2",
                    )
        for x, y, h in [(12, -8, 5), (16, -2, 3), (7, -15, 4), (-18, 5, 4)]:
            z = g(x, y)
            w.box((c + x, c + y, z), (c + x, c + y, z + h), "cactus")
            w.set(c + x + 1, c + y, z + 1, "cactus")
            w.box((c + x + 2, c + y, z + 1), (c + x + 2, c + y, z + 3), "cactus")
        lantern(w, c + 3, c - 6, g(3, -6))
    if name in ("mine", "deep"):
        dk = name == "deep"
        pool = lambda x, y: (x + 9) ** 2 / 38 + (y + 10) ** 2 / 28 < 1
        H, c = ground(
            w,
            23,
            T,
            "deep" if dk else "stone",
            "deep2" if dk else "stone2",
            "deep" if dk else "stone2",
            1,
            hole=pool,
        )
        n = w.n(64, 64, 9, 3)
        for x, y in np.argwhere(H == T - 2):
            if pool(x - c, y - c):
                w.g[x, y, T - 1 : T] = w.names["lava" if dk else "water"]
        for x in range(-20, 22):  # the mountain with a way in
            for y in range(-4, 22):
                q = ((x - 4) / 17) ** 2 + ((y - 9) / 12) ** 2
                if H[c + x, c + y] > 0 and q < 1.1:
                    for k in range(
                        T,
                        T
                        + int((17 if not dk else 13) * max(0, 1.1 - q) * (0.45 + n[c + x, c + y])),
                    ):
                        w.set(
                            c + x,
                            c + y,
                            k,
                            "deep2"
                            if dk and k % 5 == 0
                            else "deep"
                            if dk
                            else "stone2"
                            if n[c + x, c + y] > 0.55
                            else "stone",
                        )
        if not dk:
            for x in range(1, 8):
                for y in range(-6, 10):
                    w.box((c + x, c + y, T + 1), (c + x, c + y, T + 7), None)
            for y in (-5, -1, 3):
                for x in (1, 7):
                    w.box((c + x, c + y, T + 1), (c + x, c + y, T + 7), "log2")
                w.box((c + 1, c + y, T + 8), (c + 7, c + y, T + 8), "plank2")
            w.box((c + 2, c + 9, T + 1), (c + 6, c + 9, T + 6), "window")
            for y in range(-22, 9):
                if H[c + 4, c + y] > 0:
                    z = w.top(c + 4, c + y) if y < -6 else T
                    for x in range(2, 7):
                        w.set(c + x, c + y, z, "plank2" if y % 2 else "dirt")
                    for x in (2, 6):
                        w.set(c + x, c + y, z + 1, "dark")
            w.box((c + 2, c - 15, T + 2), (c + 6, c - 10, T + 4), "log")
            w.box((c + 3, c - 14, T + 4), (c + 5, c - 11, T + 5), "gold")
            lantern(w, c, c - 9, g(0, -9))
            lantern(w, c + 9, c - 7, g(9, -7))
            for x, y in [(-14, 4), (17, -4), (-3, 17)]:
                pine(w, c + x, c + y, g(x, y), 9)
        for _ in range(190):
            x, y = w.r.randint(6, 57), w.r.randint(6, 57)
            z = w.r.randint(6, 52)
            if w.g[x, y, z]:
                for _ in range(3):
                    if w.g[min(x, 63), min(y, 63), z]:
                        w.set(x, y, z, "diamond" if dk else "gold")
                    x += w.r.randint(-1, 1)
                    z += w.r.randint(-1, 1)
        if dk:
            for X, Y, s, nm in [
                (6, 6, 20, "crystal2"),
                (-9, 8, 14, "crystal"),
                (15, -3, 13, "crystal"),
                (0, -8, 6, "crystal2"),
                (-17, -2, 7, "crystal2"),
            ]:
                z = g(X, Y) - 2
                for q in range(9):
                    an = q * 2.4
                    lean = 0 if q == 0 else w.r.uniform(0.25, 0.6)
                    L = s if q == 0 else w.r.randint(max(2, s // 3), max(3, int(s * 0.7)))
                    t = max(0.6, s / 9 * (1 if q == 0 else 0.7))
                    for k in range(L):
                        rr = t * min(1, (L - k) / (L * 0.35))
                        cx, cy = (
                            c + X + math.cos(an) * (lean * k + t * (q > 0)),
                            c + Y + math.sin(an) * (lean * k + t * (q > 0)),
                        )
                        R = math.ceil(rr)
                        for i in range(-R, R + 1):
                            for j in range(-R, R + 1):
                                if abs(i) + abs(j) <= rr + 0.4:
                                    w.set(cx + i, cy + j, z + k, nm)
                lamp(
                    c + X - 2,
                    c + Y - s * 0.5,
                    z + s * 0.5,
                    "#58f0e2" if nm == "crystal" else "#8f7bff",
                    60 * s * s,
                )
    finish(mesh(w) + extra)
    warm = {
        "forest": "#ffe0b0",
        "desert": "#ffd0a0",
        "snow": "#ffd2c4",
        "mine": "#ffd9a4",
        "deep": "#b7b4ff",
    }[name]
    sky(
        [(0, "#5a6a90"), (0.5, "#a9c4e6"), (1, "#dcebff")]
        if name != "deep"
        else [(0, "#20254a"), (0.5, "#3d4a86"), (1, "#7f8fd0")],
        1.0 if name != "deep" else 0.8,
    )
    sun(38, 48, warm, 4.6 if name != "deep" else 2.4, 0.06)
    if name == "deep":
        lamp(c - 34, c - 52, 8, "#7f86ff", 42000, 12)
    camera((c - 62, c - 96, T + 62), (c, c, T - 1), 50, ortho=58)
    return 0.25
