"""A grid of coloured blocks, and the noise that shapes it."""

import math
import random

import numpy as np

# What a block is made of.
MATTE, WATER, GLOW, ICE = range(4)


def srgb(h):
    h = h.lstrip("#")
    v = [int(h[i : i + 2], 16) / 255 for i in (0, 2, 4)]
    return np.array(
        [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in v], np.float32
    )


class Noise:
    def __init__(self, seed):
        self.r = np.random.default_rng(seed)

    def __call__(self, w, h, cell, octaves=4, gain=0.5):
        out = np.zeros((w, h))
        amp, tot = 1, 0
        for o in range(octaves):
            c = max(cell / 2**o, 1.01)
            g = self.r.random((int(w / c) + 3, int(h / c) + 3))
            x, y = np.arange(w) / c, np.arange(h) / c
            xi, yi = x.astype(int), y.astype(int)
            f = lambda t: t * t * (3 - 2 * t)
            u, v = f(x - xi)[:, None], f(y - yi)[None]
            a = g[np.ix_(xi, yi)] * (1 - u) + g[np.ix_(xi + 1, yi)] * u
            b = g[np.ix_(xi, yi + 1)] * (1 - u) + g[np.ix_(xi + 1, yi + 1)] * u
            out += amp * (a * (1 - v) + b * v)
            tot += amp
            amp *= gain
        return out / tot


class World:
    def __init__(self, x, y, z, seed=1):
        self.g = np.zeros((x, y, z), np.uint8)
        self.pal = [None]
        self.names = {}
        self.n = Noise(seed)
        self.r = random.Random(seed)

    def block(self, name, color, jitter=0.08, kind=0, glow=0.0):
        self.names[name] = len(self.pal)
        self.pal.append((srgb(color), jitter, kind, glow))

    def set(self, x, y, z, name, over=True):
        x, y, z = int(x), int(y), int(z)
        g = self.g
        if (
            0 <= x < g.shape[0]
            and 0 <= y < g.shape[1]
            and 0 <= z < g.shape[2]
            and (over or not g[x, y, z])
        ):
            g[x, y, z] = self.names[name] if name else 0

    def box(self, a, b, name, over=True):
        for x in range(a[0], b[0] + 1):
            for y in range(a[1], b[1] + 1):
                for z in range(a[2], b[2] + 1):
                    self.set(x, y, z, name, over)

    def top(self, x, y):
        c = np.nonzero(self.g[int(x), int(y)])[0]
        return int(c[-1]) if len(c) else -1

    def blob(self, x, y, z, r, name, squash=1.0, hole=0.12):
        R = math.ceil(r)
        for i in range(-R, R + 1):
            for j in range(-R, R + 1):
                for k in range(-R, R + 1):
                    d = math.sqrt(i * i + j * j + (k / squash) ** 2)
                    if d <= r and not (d > r - 1 and self.r.random() < hole * 3):
                        self.set(x + i, y + j, z + k, name, False)
