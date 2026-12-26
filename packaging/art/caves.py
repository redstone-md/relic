"""The views under the ground: the mine and the crystal cave."""

import math

import numpy as np

from parts import *
from stage import *


def cave(seed, rock, rock2, X=200, Y=220, Z=110):
    w = world(X, Y, Z, seed)
    xs = np.arange(X)[:, None]
    ys = np.arange(Y)[None]
    w.g[:] = w.names[rock]
    n1, n2, n3 = w.n(X, Y, 30, 4), w.n(X, Y, 22, 4), w.n(X, Y, 9, 2)
    mid = 100 + 14 * np.sin(ys / 50)
    d = np.abs(xs - mid)
    half = 46 + 30 * n1 + 10 * np.sin(ys / 31.0)
    inside = np.clip(1 - (d / half) ** 2.4, 0, 1)
    fl = 16 + (1 - inside) * 46 * n2 + n3 * 5
    ce = 34 + inside**0.5 * 48 + n1 * 14 - n3 * 10
    r = np.abs(xs - (mid - 6)) < 13 + 5 * n3
    fl = np.where(r, 11, fl)
    F, C = fl.astype(int), ce.astype(int)
    for x in range(X):
        for y in range(Y):
            if inside[x, y] > 0 and C[x, y] > F[x, y]:
                w.g[x, y, F[x, y] + 1 : C[x, y]] = 0
            if n3[x, y] > 0.6:
                w.g[x, y, :][w.g[x, y, :] > 0] = w.names[rock2]
    w.g[:, :2] = 0
    for _ in range(260):  # stalactites
        x, y = w.r.randint(20, X - 20), w.r.randint(14, Y - 6)
        if inside[x, y] > 0.1 and C[x, y] < Z - 2:
            L = w.r.randint(4, 17)
            for k in range(L):
                R = (L - k) / 7
                for i in range(-2, 3):
                    for j in range(-2, 3):
                        if i * i + j * j <= R * R:
                            w.set(x + i, y + j, C[x, y] - k, rock2)
    return w, F, C, inside, r


def veins(w, F, C, ins, n, names, y1=170):
    for _ in range(n):
        x, y, z = w.r.randint(10, 190), w.r.randint(8, y1), w.r.randint(8, 95)
        nm = w.r.choice(names)
        for _ in range(w.r.randint(3, 9)):
            if 0 < x < 199 and 0 < y < 219 and w.g[x, y, z]:
                w.set(x, y, z, nm)
            x += w.r.randint(-1, 1)
            y += w.r.randint(-1, 1)
            z = min(100, max(2, z + w.r.randint(-1, 1)))


def mine():
    w, F, C, ins, r = cave(11, "stone2", "dark")
    veins(w, F, C, ins, 1500, ["gold"])
    for x, y in np.argwhere(r):
        if F[x, y] <= 12 and w.g[x, y, 13] == 0:
            w.g[x, y, F[x, y] + 1 : 14] = w.names["water"]
    Lz = []

    def bridge(y, z, x0, x1):
        for x in range(x0, x1):
            sag = round(2.2 * (1 - ((x - (x0 + x1) / 2) / ((x1 - x0) / 2)) ** 2))
            for j in range(4):
                w.set(x, y + j, z - sag, "plank" if x % 2 else "plank2")
            for j in (0, 3):
                w.set(x, y + j, z - sag + 2, "log2")
                if x % 8 == 0:
                    w.box((x, y + j, z - sag), (x, y + j, z - sag + 3), "log2")
                    if x % 16 == 0:
                        w.set(x, y + j, z - sag + 4, "lamp")
                        Lz.append((x + 0.5, y + j - 0.7, z - sag + 4.5))

    bridge(64, 44, 30, 172)
    bridge(120, 58, 30, 170)
    for sx in (84, 138):
        for y in (64, 67):
            w.box((sx, y, 8), (sx, y, 43), "log2")
        for k in range(14, 42, 6):
            w.box((sx, 64, k), (sx, 67, k), "log2")
    # cabin on the right bank and a rail bed to it
    hx, hy, z = 128, 40, 22
    w.box((hx - 10, hy - 22, 8), (hx + 30, hy + 14, z), "stone", True)
    w.box((hx - 10, hy - 22, z + 1), (hx + 22, hy + 14, z + 17), None)
    house(w, hx, hy, z + 1, 10, 10, 5, "roof")
    for p in [(hx - 6, hy - 4), (hx + 14, hy - 4), (hx - 6, hy - 18), (hx + 8, hy - 18)]:
        lantern(w, *p, z + 1)
        Lz.append((p[0] + 0.5, p[1] - 0.7, z + 5.5))
    for y in range(hy - 22, hy - 1):
        w.box((hx + 3, y, z), (hx + 7, y, z), "plank2" if y % 2 else "dirt")
    # the hole the light falls through
    for x in range(200):
        for y in range(220):
            if ((x - 92) / 19) ** 2 + ((y - 150) / 22) ** 2 < 1:
                w.g[x, y, 45:] = 0
    finish(mesh(w), ("#c9a878", 0.8), 60, 260)
    sky([(0, "#ffe2ae"), (0.5, "#ffeccb"), (1, "#fff3dc")], 0.55)
    sun(66, 20, "#ffe0aa", 9)
    for p in Lz:
        lamp(*p, "#ffab4f", 1500)
    lamp(92, 140, 60, "#ffd798", 60000, 12)
    camera((100, 1, 40), (100, 100, 40), 21)
    return 0.95


def deep():
    w, F, C, ins, r = cave(29, "deep", "deep2")
    veins(w, F, C, ins, 380, ["diamond"])
    for x, y in np.argwhere(r):
        if F[x, y] <= 12 and w.g[x, y, 13] == 0:
            w.g[x, y, F[x, y] + 1 : 14] = w.names["wdeep"]
    P = []

    def crystal(x, y, s, nm, up=1):
        z = int(F[x, y]) if up > 0 else int(C[x, y])
        for q in range(9):  # a cluster: one tall shard, shorter ones leaning out
            an = q * 2.4
            lean = 0 if q == 0 else w.r.uniform(0.25, 0.7)
            L = s if q == 0 else w.r.randint(s // 3, int(s * 0.75))
            t = max(0.6, s / 9 * (1 if q == 0 else 0.7))
            for k in range(L):
                rr = t * min(1, (L - k) / (L * 0.35))
                cx, cy = (
                    x + math.cos(an) * (lean * k + t * (q > 0)),
                    y + math.sin(an) * (lean * k + t * (q > 0)),
                )
                R = math.ceil(rr)
                for i in range(-R, R + 1):
                    for j in range(-R, R + 1):
                        if abs(i) + abs(j) <= rr + 0.4:
                            w.set(cx + i, cy + j, z + up * k, nm)
        P.append((x, y - s * 0.4, z + up * s * 0.6, nm, s))

    for x, y, s, nm in [
        (136, 46, 17, "crystal"),
        (158, 74, 24, "crystal2"),
        (60, 60, 12, "crystal2"),
        (48, 96, 22, "crystal"),
        (128, 118, 18, "crystal"),
        (76, 132, 16, "crystal2"),
        (146, 28, 8, "crystal2"),
        (110, 160, 26, "crystal2"),
    ]:
        crystal(x, y, s, nm)
    for x, y, s, nm in [
        (120, 70, 13, "crystal2"),
        (76, 86, 15, "crystal"),
        (104, 124, 18, "crystal"),
    ]:
        crystal(x, y, s, nm, -1)
    finish(mesh(w), ("#263a63", 0.8), 50, 230)
    sky([(0, "#1b2b52"), (1, "#1b2b52")], 0.5)
    for x, y, z, nm, s in P:
        lamp(x, y, z, "#58f0e2" if nm == "crystal" else "#8f7bff", 190 * s * s * 0.55, 3)
    lamp(96, 205, 42, "#ff8a4a", 90000, 10)
    camera((100, 1, 40), (100, 100, 36), 21)
    return 0.9
