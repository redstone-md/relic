"""Everything that touches Blender: meshes, materials, light and the camera."""

import math

import bpy
import numpy as np
from mathutils import Vector

from voxels import srgb


def mesh(world, name="world"):
    """The faces of the blocks that can be seen, one object per material."""
    g = np.pad(world.g, 1)
    pal = world.pal
    objs = []
    kinds = np.array([255] + [p[2] for p in pal[1:]], np.uint8)[g]
    rng = np.random.default_rng(5)
    dirs = [
        ((1, 0, 0), [(1, 0, 0), (1, 1, 0), (1, 1, 1), (1, 0, 1)]),
        ((-1, 0, 0), [(0, 1, 0), (0, 0, 0), (0, 0, 1), (0, 1, 1)]),
        ((0, 1, 0), [(1, 1, 0), (0, 1, 0), (0, 1, 1), (1, 1, 1)]),
        ((0, -1, 0), [(0, 0, 0), (1, 0, 0), (1, 0, 1), (0, 0, 1)]),
        ((0, 0, 1), [(0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1)]),
        ((0, 0, -1), [(0, 1, 0), (1, 1, 0), (1, 0, 0), (0, 0, 0)]),
    ]
    tint = 1 + (rng.random(g.shape) - 0.5) * 2
    base = np.array([[0, 0, 0]] + [p[0] for p in pal[1:]], np.float32)
    jit = np.array([0] + [p[1] for p in pal[1:]])
    glow = np.array([0] + [p[3] for p in pal[1:]])
    for kind in (0, 1, 2, 3):
        me = (g > 0) & (kinds == kind)
        if not me.any():
            continue
        V, C, G = [], [], []
        for d, q in dirs:
            nb = np.roll(g, (-d[0], -d[1], -d[2]), (0, 1, 2))
            nk = np.roll(kinds, (-d[0], -d[1], -d[2]), (0, 1, 2))
            see = me & ((nb == 0) | ((nk != kind) & np.isin(nk, (1, 3))))
            p = np.argwhere(see)
            if not len(p):
                continue
            V.append((p[:, None, :] + np.array(q)[None]).reshape(-1, 3) - 1)
            ids = g[see]
            c = base[ids] * (1 + (jit[ids] * tint[see] * 1.0)[:, None])
            C.append(c)
            G.append(glow[ids])
        V = np.concatenate(V).astype(np.float32)
        C = np.clip(np.concatenate(C), 0, 1)
        G = np.concatenate(G)
        n = len(V) // 4
        if kind == 1:
            V[:, 2] -= 0.15
        m = bpy.data.meshes.new(f"{name}{kind}")
        m.vertices.add(len(V))
        m.vertices.foreach_set("co", V.ravel())
        m.loops.add(n * 4)
        m.loops.foreach_set("vertex_index", np.arange(n * 4))
        m.polygons.add(n)
        m.polygons.foreach_set("loop_start", np.arange(n) * 4)
        a = m.attributes.new("tone", "FLOAT_COLOR", "FACE")
        a.data.foreach_set("color", np.c_[C, G].astype(np.float32).ravel())
        m.update()
        m.validate()
        o = bpy.data.objects.new(m.name, m)
        bpy.context.scene.collection.objects.link(o)
        o["kind"] = kind
        objs.append(o)
    return objs


def material(kind, fog=None, near=0, far=1, grain=0.16):
    m = bpy.data.materials.new(f"k{kind}")
    m.use_nodes = True
    t = m.node_tree
    N, L = t.nodes, t.links
    b = N["Principled BSDF"]
    out = N["Material Output"]
    a = N.new("ShaderNodeAttribute")
    a.attribute_name = "tone"
    geo = N.new("ShaderNodeNewGeometry")
    add = N.new("ShaderNodeVectorMath")
    add.operation = "MULTIPLY_ADD"
    add.inputs[1].default_value = (8, 8, 8)
    add.inputs[2].default_value = (0.013, 0.013, 0.013)
    fl = N.new("ShaderNodeVectorMath")
    fl.operation = "FLOOR"
    wn = N.new("ShaderNodeTexWhiteNoise")
    wn.noise_dimensions = "3D"
    L.new(geo.outputs["Position"], add.inputs[0])
    L.new(add.outputs[0], fl.inputs[0])
    L.new(fl.outputs[0], wn.inputs["Vector"])
    mp = N.new("ShaderNodeMapRange")
    mp.inputs["To Min"].default_value = 1 - grain
    mp.inputs["To Max"].default_value = 1 + grain
    L.new(wn.outputs["Value"], mp.inputs["Value"])
    mul = N.new("ShaderNodeVectorMath")
    mul.operation = "SCALE"
    L.new(a.outputs["Color"], mul.inputs[0])
    L.new(mp.outputs[0], mul.inputs["Scale"])
    L.new(mul.outputs[0], b.inputs["Base Color"])
    b.inputs["Roughness"].default_value = 0.9
    b.inputs["Specular IOR Level"].default_value = 0.2
    if kind == 1:
        b.inputs["Roughness"].default_value = 0.06
        b.inputs["Specular IOR Level"].default_value = 0.8
        no = N.new("ShaderNodeTexNoise")
        no.inputs["Scale"].default_value = 0.9
        bu = N.new("ShaderNodeBump")
        bu.inputs["Strength"].default_value = 0.12
        L.new(geo.outputs["Position"], no.inputs["Vector"])
        L.new(no.outputs[0], bu.inputs["Height"])
        L.new(bu.outputs[0], b.inputs["Normal"])
    if kind == 3:
        b.inputs["Roughness"].default_value = 0.15
    if kind == 2:
        L.new(mul.outputs[0], b.inputs["Emission Color"])
        L.new(a.outputs["Alpha"], b.inputs["Emission Strength"])
    if fog is not None and kind != 2:
        cam = N.new("ShaderNodeCameraData")
        r = N.new("ShaderNodeMapRange")
        r.interpolation_type = "SMOOTHSTEP"
        r.inputs["From Min"].default_value = near
        r.inputs["From Max"].default_value = far
        r.inputs["To Max"].default_value = fog[1]
        L.new(cam.outputs["View Distance"], r.inputs["Value"])
        e = N.new("ShaderNodeEmission")
        e.inputs["Color"].default_value = (*srgb(fog[0]), 1)
        lp = N.new("ShaderNodeLightPath")
        mm = N.new("ShaderNodeMath")
        mm.operation = "MULTIPLY"
        L.new(r.outputs[0], mm.inputs[0])
        L.new(lp.outputs["Is Camera Ray"], mm.inputs[1])
        mx = N.new("ShaderNodeMixShader")
        L.new(mm.outputs[0], mx.inputs[0])
        L.new(b.outputs[0], mx.inputs[1])
        L.new(e.outputs[0], mx.inputs[2])
        L.new(mx.outputs[0], out.inputs["Surface"])
    return m


def sky(stops, strength=1.0, view=None):
    """stops: [(elevation 0..1, hex)]; what the camera sees and what lights the scene."""
    w = bpy.data.worlds.new("w")
    bpy.context.scene.world = w
    w.use_nodes = True
    N, L = w.node_tree.nodes, w.node_tree.links
    tc = N.new("ShaderNodeTexCoord")
    sp = N.new("ShaderNodeSeparateXYZ")
    L.new(tc.outputs["Generated"], sp.inputs[0])
    mr = N.new("ShaderNodeMapRange")
    mr.inputs["From Min"].default_value = -0.1
    mr.inputs["From Max"].default_value = 1
    L.new(sp.outputs["Z"], mr.inputs["Value"])
    cr = N.new("ShaderNodeValToRGB")
    el = cr.color_ramp.elements
    while len(el) < len(stops):
        el.new(0.5)
    for e, (p, c) in zip(el, stops):
        e.position = p
        e.color = (*srgb(c), 1)
    L.new(mr.outputs[0], cr.inputs[0])
    bg = N["Background"]
    L.new(cr.outputs[0], bg.inputs["Color"])
    bg.inputs["Strength"].default_value = strength


def sun(elev, azim, color, power, size=0.02):
    l = bpy.data.lights.new("sun", "SUN")
    l.energy = power
    l.color = srgb(color)
    l.angle = size
    o = bpy.data.objects.new("sun", l)
    o.rotation_euler = (math.radians(90 - elev), 0, math.radians(azim))
    bpy.context.scene.collection.objects.link(o)


def lamp(x, y, z, color, power, r=0.4):
    l = bpy.data.lights.new("p", "POINT")
    l.energy = power
    l.color = srgb(color)
    l.shadow_soft_size = r
    l.specular_factor = 0.0
    o = bpy.data.objects.new("p", l)
    o.location = (x, y, z)
    o.visible_glossy = False
    o.visible_camera = False
    bpy.context.scene.collection.objects.link(o)


def camera(pos, look, lens, ortho=None, fstop=None):
    c = bpy.data.cameras.new("c")
    c.lens = lens
    c.clip_end = 2000
    if ortho:
        c.type = "ORTHO"
        c.ortho_scale = ortho
    o = bpy.data.objects.new("c", c)
    o.location = pos
    o.rotation_euler = (Vector(look) - Vector(pos)).to_track_quat("-Z", "Y").to_euler()
    if fstop:
        c.dof.use_dof = True
        c.dof.focus_distance = (Vector(look) - Vector(pos)).length
        c.dof.aperture_fstop = fstop
    bpy.context.scene.collection.objects.link(o)
    bpy.context.scene.camera = o


def render(w, h, samples, out, clear=False, exposure=0.0, look="AgX - Punchy"):
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.samples = samples
    s.cycles.use_denoising = True
    s.cycles.max_bounces = 5
    s.cycles.sample_clamp_indirect = 4
    s.render.resolution_x, s.render.resolution_y = w, h
    s.render.film_transparent = clear
    s.render.filepath = out
    s.view_settings.view_transform = "AgX"
    s.view_settings.look = look
    s.view_settings.exposure = exposure
    bpy.ops.render.render(write_still=True)


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def finish(objs, fog=None, near=0, far=1, move=None):
    ms = {}
    for o in objs:
        k = o["kind"]
        ms.setdefault(k, material(k, fog, near, far))
        o.data.materials.append(ms[k])
        if move:
            o.location = move[0]
            o.scale = (move[1],) * 3
