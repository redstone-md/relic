"""What the scenes are built from: colours, trees, houses and small things."""

import bpy
import numpy as np

from voxels import World, srgb

PAL = dict(
    grass=("#86a544", 0.12),
    grass2=("#a5b850", 0.12),
    dirt=("#8a6242", 0.10),
    stone=("#8b8c93", 0.08),
    stone2=("#74767f", 0.08),
    dark=("#4a4c57", 0.08),
    sand=("#e6c38a", 0.05),
    sand2=("#d6a868", 0.05),
    red=("#c26d43", 0.06),
    red2=("#d98a57", 0.06),
    red3=("#a9553a", 0.06),
    snow=("#eef3fb", 0.03),
    leaf=("#4f8b3c", 0.16),
    leaf2=("#6ea345", 0.16),
    leaf3=("#e08a3c", 0.15),
    leaf4=("#d9b13f", 0.15),
    pine=("#2f5d4c", 0.14),
    pine2=("#3c7058", 0.14),
    log=("#6b4a33", 0.10),
    log2=("#4a3529", 0.10),
    plank=("#b3854f", 0.09),
    plank2=("#8c6239", 0.09),
    roof=("#8a3d34", 0.10),
    roof2=("#3f5268", 0.10),
    cactus=("#5c9148", 0.10),
    path=("#c2a06a", 0.08),
    deep=("#3b3e4c", 0.10),
    deep2=("#2c2f3b", 0.10),
    pink=("#f19ac0", 0.10),
    red_f=("#e2503f", 0.08),
    yel=("#f6cf4b", 0.08),
    white=("#ffffff", 0.02),
    wool=("#f3efe6", 0.03),
)
GLOW = dict(
    lamp=("#ffbe62", 5.0),
    window=("#ffa94d", 3.2),
    lava=("#ff4a08", 1.5),
    gold=("#ffc83d", 0.7),
    crystal=("#10b8ac", 0.55),
    crystal2=("#6a3df0", 0.75),
    diamond=("#4fe8e0", 0.7),
)
WATER = dict(water="#2f8fa8", wdeep="#1b5a86")


def world(x, y, z, seed):
    w = World(x, y, z, seed)
    for k, v in PAL.items():
        w.block(k, *v)
    for k, v in GLOW.items():
        w.block(k, v[0], 0.06, 2, v[1])
    for k, v in WATER.items():
        w.block(k, v, 0.02, 1)
    w.block("ice", "#a9d8ee", 0.03, 3)
    return w


def terrain(w, H, cover, under, base, depth=3):
    X, Y = H.shape
    for x in range(X):
        for y in range(Y):
            h = min(int(H[x, y]), w.g.shape[2] - 1)
            if h < 0:
                continue
            w.g[x, y, : max(h - depth, 0)] = w.names[base]
            w.g[x, y, max(h - depth, 0) : h] = w.names[under]
            w.g[x, y, h] = w.names[cover(x, y, h) if callable(cover) else cover]


def oak(w, x, y, z, h, r, leaves=("leaf", "leaf2")):
    w.box((x, y, z), (x, y, z + h), "log")
    for i in range(4):
        w.blob(
            x + w.r.randint(-1, 1) * (i > 0) * r // 2,
            y + w.r.randint(-1, 1) * (i > 0) * r // 2,
            z + h + w.r.randint(0, 2),
            r - (i > 0),
            leaves[i % 2],
            0.8,
        )


def pine(w, x, y, z, h, snow=0.0, leaves=("pine", "pine2")):
    w.box((x, y, z), (x, y, z + 3), "log2")
    for k in range(h):
        r = (h - k) * 0.33 + 0.6 * (k % 2 == 0)
        for i in range(-6, 7):
            for j in range(-6, 7):
                if i * i + j * j <= r * r:
                    zz = z + 2 + k
                    w.set(x + i, y + j, zz, leaves[k % 2], False)
                    if (
                        snow
                        and i * i + j * j > (r - 1.3) ** 2
                        and k % 2 == 0
                        and w.r.random() < snow
                    ):
                        w.set(x + i, y + j, zz + 1, "snow", False)
    w.set(x, y, z + 2 + h, "snow" if snow else leaves[0])


def house(w, x, y, z, a, b, h, roof, wall="plank", snow=False, door=True):
    """front faces -y; ridge runs along y"""
    w.box((x, y, z - 3), (x + a, y + b, z - 1), "stone2")
    w.box((x, y, z), (x + a, y + b, z + h), wall)
    w.box((x + 1, y + 1, z), (x + a - 1, y + b - 1, z + h), None)
    for i in (0, a):
        for j in (0, b):
            w.box((x + i, y + j, z), (x + i, y + j, z + h), "log2")
    k = 0
    while k <= a // 2 + 1:
        l, r = x - 1 + k, x + a + 1 - k
        if l > r:
            break
        zz = z + h + k
        for j in range(-1, b + 2):
            for q in {l, r} if l < r else {l}:
                w.set(q, y + j, zz, roof)
                if snow:
                    w.set(q, y + j, zz + 1, "snow", False)
        for q in range(l + 1, r):
            for j in (0, b):
                w.set(q, y + j, zz, wall)
        k += 1
    m = x + a // 2
    for q in (x + 2, x + a - 2):
        w.box((q, y, z + 2), (q, y, z + 3), "window")
        w.box((q, y + b, z + 2), (q, y + b, z + 3), "window")
    for q in range(2, b - 1, 3):
        for s in (x, x + a):
            w.box((s, y + q, z + 2), (s, y + q, z + 3), "window")
    w.box((m, y, z), (m, y, z + 2), "log2")
    w.set(m, y, z + h + 1, "window")


def lantern(w, x, y, z, post=3):
    w.box((x, y, z), (x, y, z + post), "log2")
    w.set(x, y, z + post + 1, "lamp")


def clouds(w0, n, box, z, seed, scale=2):
    w = World(box[0], box[1], 6, seed)
    w.block("c", "#ffffff", 0.0)
    N = w.n(box[0], box[1], 16, 3)
    w.g[:, :, 1:3][N > 0.60] = 1
    w.g[:, :, 3][N > 0.67] = 1
    return w


def bits(pts):
    """small cubes: flowers and tufts. [(x, y, z, size, hex)]"""
    q = np.array(
        [(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0), (0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1)],
        float,
    )
    f = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
    V, F, C = [], [], []
    for x, y, z, s, h in pts:
        b = len(V)
        V += [
            tuple(np.array((x, y, z)) + k * np.array(s if isinstance(s, tuple) else (s,) * 3))
            for k in q
        ]
        F += [tuple(b + i for i in g) for g in f]
        C += [(*srgb(h), 0)] * 6
    m = bpy.data.meshes.new("bits")
    m.from_pydata(V, [], F)
    a = m.attributes.new("tone", "FLOAT_COLOR", "FACE")
    a.data.foreach_set("color", np.array(C, np.float32).ravel())
    o = bpy.data.objects.new("bits", m)
    bpy.context.scene.collection.objects.link(o)
    o["kind"] = 0
    return [o]


def meadow(w, n, area, on, colors=("#f2f0e6", "#f7cf4a", "#e85a48", "#c78be8")):
    P = []
    for _ in range(n):
        x, y = w.r.randint(*area[0]), w.r.randint(*area[1])
        z = w.top(x, y)
        if w.g[x, y, z] not in [w.names[k] for k in on]:
            continue
        fl = w.r.random() < 0.35
        c = w.r.choice(colors)
        for _ in range(w.r.randint(2, 5)):
            u, v = x + w.r.uniform(0.05, 0.8), y + w.r.uniform(0.05, 0.8)
            h = w.r.uniform(0.3, 0.75)
            P.append((u, v, z + 1, (0.1, 0.1, h), w.r.choice(["#7d9c3d", "#9fb44c", "#b9bf5a"])))
            if fl:
                P.append((u - 0.08, v - 0.08, z + 1 + h, 0.26, c))
    return bits(P)
