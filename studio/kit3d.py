"""A product-photography studio for Blender (Cycles).

Import it from a scene file, build the set in functions, and finish with shoot():

    from kit3d import *
    PAL.update(red="#FF1A1A", bone="#F6F4EC")

    def poster():
        cove("red")
        slab(2, 3, .05, art("poster"), mat("bone"), loc=(0, 0, 1.6), rot=(-6, 0, 12))
        sun((50, 8, -36)); softbox((-6, -8, 6), (0, 0, 1.5), (3, 6), 600)
        camera((0, -14, 2.4), (0, 0, 1.6), 70)

    shoot(dict(poster=poster))

Conventions: objects stand in XZ and face -Y, one unit is whatever suits the set, drawings have y
growing downwards. Colours are palette names or hex values.
"""

import math
import os
import sys

import bpy
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(sys.argv[sys.argv.index("--python") + 1])) if "--python" in sys.argv else os.getcwd()
PAL = {}

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
_materials = {}


# --- geometry in the brand's own terms -------------------------------------------------------


def P(x, y):
    return ("P", x, y)


def A(cx, cy, r, a0, a1):
    return ("A", cx, cy, r, a0, a1)


def points(strand, segments=20):
    """Points and arcs into a plain polyline; `segments` per quarter turn."""
    out = []
    for s in strand:
        if s[0] == "P":
            new = [(s[1], s[2])]
        else:
            _, cx, cy, r, a0, a1 = s
            n = max(3, round(segments * abs(a1 - a0) / 90))
            turn = [math.radians(a0 + (a1 - a0) * k / n) for k in range(n + 1)]
            new = [(cx + r * math.cos(t), cy + r * math.sin(t)) for t in turn]
        out += [q for q in new[:1] if not out or math.dist(out[-1], q) > 1e-5] + new[1:]
    return out


def corner(r, z, radius, a0, a1, n=8):
    """Rounded corner for a revolve() profile."""
    turn = [math.radians(a0 + (a1 - a0) * i / n) for i in range(n + 1)]
    return [(r + radius * math.cos(t), z + radius * math.sin(t)) for t in turn]


# --- materials -------------------------------------------------------------------------------


def linear(c):
    c = PAL.get(c, c).lstrip("#")
    v = [int(c[i : i + 2], 16) / 255 for i in (0, 2, 4)]
    return [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in v] + [1]


def _principled(name, **inputs):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    b = m.node_tree.nodes["Principled BSDF"]
    for k, v in inputs.items():
        b.inputs[k.replace("_", " ")].default_value = v
    return m, b


def _grain(m, b, strength):
    """Fine surface noise: paper, rubber, plaster."""
    n, link = m.node_tree.nodes, m.node_tree.links.new
    where, noise, bump = n.new("ShaderNodeTexCoord"), n.new("ShaderNodeTexNoise"), n.new("ShaderNodeBump")
    noise.inputs["Scale"].default_value, noise.inputs["Detail"].default_value = 60, 8
    bump.inputs["Strength"].default_value, bump.inputs["Distance"].default_value = strength, 0.01
    link(where.outputs["Object"], noise.inputs["Vector"])
    link(noise.outputs["Fac"], bump.inputs["Height"])
    link(bump.outputs["Normal"], b.inputs["Normal"])


def mat(color, rough=0.45, coat=0, bump=0, metal=0, film=0):
    """Solid colour. `coat` is lacquer, `film` an iridescent layer in nanometres (pearl: 380-520)."""
    key = (color, rough, coat, bump, metal, film)
    if key not in _materials:
        m, b = _principled(
            str(key), Base_Color=linear(color), Roughness=rough, Coat_Weight=coat, Coat_Roughness=0.06, Metallic=metal
        )
        if film:
            b.inputs["Thin Film Thickness"].default_value = film
            b.inputs["Thin Film IOR"].default_value = 1.45
        if bump:
            _grain(m, b, bump)
        _materials[key] = m
    return _materials[key]


def glass(color="#FFFFFF", rough=0, ior=1.45):
    return _principled("glass", Base_Color=linear(color), Transmission_Weight=1, Roughness=rough, IOR=ior)[0]


def glow(color, strength):
    """A lamp you can see. Above 2 the colour starts to burn towards white."""
    return _principled("glow", Base_Color=linear(color), Emission_Color=linear(color), Emission_Strength=strength)[0]


def art(name, rough=0.45, coat=0, emit=0, bump=0):
    """Printed artwork from art/<name>.png. `emit` turns it into a screen."""
    m, b = _principled(name, Roughness=rough, Coat_Weight=coat, Coat_Roughness=0.06)
    n, link = m.node_tree.nodes, m.node_tree.links.new
    image = n.new("ShaderNodeTexImage")
    image.image = bpy.data.images.load(os.path.join(HERE, "art", name + ".png"), check_existing=True)
    image.interpolation = "Cubic"
    link(image.outputs["Color"], b.inputs["Base Color"])
    if emit:
        link(image.outputs["Color"], b.inputs["Emission Color"])
        b.inputs["Emission Strength"].default_value = emit
    if bump:
        _grain(m, b, bump)
    return m


# --- objects ---------------------------------------------------------------------------------


def _place(o, parent=None, loc=None, rot=None):
    scene.collection.objects.link(o)
    if parent:
        o.parent = parent
    if loc:
        o.location = loc
    if rot:
        o.rotation_euler = [math.radians(a) for a in rot]
    return o


def group(loc=(0, 0, 0), rot=(0, 0, 0), scale=1, parent=None):
    """Empty parent, to move several pieces together."""
    e = _place(bpy.data.objects.new("group", None), parent, loc, rot)
    e.scale = (scale,) * 3
    return e


def mesh(name, verts, faces, materials, uvs=None, smooth=False, bevel=0, segments=3, **place):
    d = bpy.data.meshes.new(name)
    d.from_pydata(verts, [], faces)
    d.update()
    if uvs:
        layer = d.uv_layers.new()
        for p in d.polygons:
            order = list(p.vertices)
            for loop, v in zip(p.loop_indices, p.vertices):
                layer.data[loop].uv = uvs[p.index][order.index(v)]
    for m in materials if isinstance(materials, list) else [materials]:
        d.materials.append(m)
    o = _place(bpy.data.objects.new(name, d), **place)
    if smooth or bevel:
        for p in d.polygons:
            p.use_smooth = True
    if bevel:
        b = o.modifiers.new("bevel", "BEVEL")
        b.width, b.segments, b.limit_method, b.angle_limit = bevel, segments, "ANGLE", math.radians(35)
        o.modifiers.new("normals", "WEIGHTED_NORMAL").keep_sharp = True
    return o


def ribbon(strand, thickness, depth, material, bevel=0.015, segments=24, **place):
    """One strand as a solid band, cut square at the ends."""
    q = points(strand, segments)
    closed = len(q) > 3 and math.dist(q[0], q[-1]) < 1e-4
    if closed:
        q = q[:-1]
    n, left, right = len(q), [], []

    def direction(a, b):
        k = math.dist(a, b)
        return (b[0] - a[0]) / k, (b[1] - a[1]) / k

    for i, (x, y) in enumerate(q):
        before = direction(q[i - 1], q[i]) if i or closed else None
        after = direction(q[i], q[(i + 1) % n]) if i < n - 1 or closed else None
        before, after = before or after, after or before
        nx, ny = -(before[1] + after[1]), before[0] + after[0]
        k = math.hypot(nx, ny) or 1
        nx, ny = nx / k, ny / k
        reach = thickness / 2 / max(0.35, -nx * before[1] + ny * before[0])  # mitre, limited on sharp turns
        left.append((x + nx * reach, y + ny * reach))
        right.append((x - nx * reach, y - ny * reach))

    verts = [(x, d, -z) for d in (0, depth) for side in (left, right) for x, z in side]
    faces = []
    for i in range(n if closed else n - 1):
        j = (i + 1) % n
        faces += [(i, j, n + j, n + i), (2 * n + j, 2 * n + i, 3 * n + i, 3 * n + j)]
        faces += [(j, i, 2 * n + i, 2 * n + j), (n + i, n + j, 3 * n + j, 3 * n + i)]
    if not closed:
        faces += [(0, n, 3 * n, 2 * n), (n - 1, 3 * n - 1, 4 * n - 1, 2 * n - 1)]
    return mesh("ribbon", verts, faces, material, bevel=bevel, **place)


def ribbons(strands, thickness, depth, material, **k):
    return [ribbon(s, thickness, depth, material, **k) for s in strands]


def tube(strand, radius, material, **place):
    """One strand as round wire."""
    c = bpy.data.curves.new("tube", "CURVE")
    c.dimensions, c.bevel_depth, c.bevel_resolution, c.use_fill_caps = "3D", radius, 8, True
    q = points(strand, 24)
    line = c.splines.new("POLY")
    line.points.add(len(q) - 1)
    line.use_smooth = True
    for p, (x, y) in zip(line.points, q):
        p.co = (x, 0, -y, 1)
    c.materials.append(material)
    return _place(bpy.data.objects.new("tube", c), **place)


def plate(rings, depth, material, scale=1, bevel=0, loc=(0, 0, 0), rot=(0, 0, 0), parent=None):
    """Closed rings with holes, such as letters from draw.outline(), as a solid sign."""
    c = bpy.data.curves.new("plate", "CURVE")
    c.dimensions, c.fill_mode = "2D", "BOTH"
    c.extrude, c.bevel_depth = depth / 2 / scale, bevel / scale
    for ring in rings:
        line = c.splines.new("POLY")
        line.points.add(len(ring) - 1)
        line.use_cyclic_u = True
        for p, (x, y) in zip(line.points, ring):
            p.co = (x, -y, 0, 1)
    c.materials.append(material)
    g = group(loc, rot, scale, parent)
    _place(bpy.data.objects.new("plate", c), g, rot=(90, 0, 0))
    return g


def slab(w, h, d, front, side=None, back=None, radius=0, bevel=0.01, **place):
    """Card, poster, phone, sign: artwork on the front, optional rounded corners."""
    if radius:
        centres = ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270))
        edge = []
        for sx, sz, start in centres:
            for a in range(start, start + 91, 9):
                t = math.radians(a)
                edge.append((sx * (w / 2 - radius) + radius * math.cos(t), sz * (h / 2 - radius) + radius * math.sin(t)))
    else:
        edge = [(w / 2, h / 2), (-w / 2, h / 2), (-w / 2, -h / 2), (w / 2, -h / 2)]
    n = len(edge)
    verts = [(x, y, z) for y in (-d / 2, d / 2) for x, z in edge]
    faces = [tuple(range(n)), tuple(range(2 * n - 1, n - 1, -1))]
    faces += [(i, n + i, n + (i + 1) % n, (i + 1) % n) for i in range(n)]
    uv = [(x / w + 0.5, z / h + 0.5) for x, z in edge]
    uvs = [uv, [(1 - u, v) for u, v in reversed(uv)]] + [[(0, 0)] * 4] * n
    side = side or front
    o = mesh("slab", verts, faces, [front, side, back or side], uvs, bevel=bevel, segments=2, **place)
    for i, p in enumerate(o.data.polygons):
        p.material_index = {0: 0, 1: 2}.get(i, 1)
    return o


def revolve(profile, material, wrap=None, segments=128, **place):
    """Bottles, jars, lamps, wheels. `profile` is [(radius, z)] from bottom to top.

    `wrap=(z0, z1)` puts the artwork on that band, with the seam at the back.
    """
    n, verts, faces, uvs = len(profile), [], [], []
    for i in range(segments + 1):
        t = math.pi / 2 + 2 * math.pi * i / segments
        verts += [(r * math.cos(t), r * math.sin(t), z) for r, z in profile]
    for i in range(segments):
        for j in range(n - 1):
            faces.append((i * n + j, (i + 1) * n + j, (i + 1) * n + j + 1, i * n + j + 1))
            v = [(profile[k][1] - wrap[0]) / (wrap[1] - wrap[0]) if wrap else 0 for k in (j, j + 1)]
            u = (i / segments, (i + 1) / segments)
            uvs.append([(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])])
    return mesh("revolve", verts, faces, material, uvs, smooth=True, **place)


def sphere(radius, material, loc=(0, 0, 0), scale=(1, 1, 1), parent=None):
    bpy.ops.mesh.primitive_uv_sphere_add(radius=radius, segments=128, ring_count=64, location=loc)
    o = bpy.context.object
    o.data.materials.append(material)
    bpy.ops.object.shade_smooth()
    o.scale = scale
    if parent:
        o.parent = parent
    return o


def dome(radius, height, material, loc=(0, 0, 0), **k):
    """Half lens facing the camera: buttons, lamps, badges."""
    turn = [math.radians(a) for a in range(0, 91, 5)]
    profile = [(radius * math.sin(t), height * math.cos(t)) for t in turn]
    return revolve(profile, material, loc=loc, rot=(90, 0, 0), **k)


# --- set, light and camera -------------------------------------------------------------------


def cove(color, y=6, radius=5, rough=0.7, width=60, height=30):
    """Seamless backdrop. Raise `y` when the curve cuts through a tall object."""
    side = [(-34, 0), (y - radius, 0)]
    for a in range(1, 21):
        t = a * math.pi / 40
        side.append((y - radius + radius * math.sin(t), radius - radius * math.cos(t)))
    side.append((y, height))
    verts = [(x, a, b) for a, b in side for x in (-width / 2, width / 2)]
    faces = [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(len(side) - 1)]
    return mesh("cove", verts, faces, mat(color, rough), smooth=True)


def sun(rot, power=4, softness=1.2, color=(1, 0.96, 0.9)):
    """Hard light with a defined shadow. `softness` is the apparent size in degrees."""
    lamp = bpy.data.lights.new("sun", "SUN")
    lamp.energy, lamp.angle, lamp.color = power, math.radians(softness), color
    return _place(bpy.data.objects.new("sun", lamp), rot=rot)


def _aim(o, loc, target):
    o.location = loc
    o.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()


def softbox(loc, target, size, power, color=(1, 1, 1)):
    lamp = bpy.data.lights.new("softbox", "AREA")
    lamp.shape, (lamp.size, lamp.size_y), lamp.energy, lamp.color = "RECTANGLE", size, power, color
    o = _place(bpy.data.objects.new("softbox", lamp))
    _aim(o, loc, target)
    return o


def _world():
    w = scene.world = bpy.data.worlds.new("world")
    w.use_nodes = True
    return w.node_tree, w.node_tree.nodes["Background"]


def world(color, strength):
    """Flat ambient light."""
    _, b = _world()
    b.inputs[0].default_value, b.inputs[1].default_value = linear(color), strength


BANDS = ((0.12, 0), (0.3, 0.15), (0.42, 1.9), (0.5, 0.25), (0.62, 0.5), (0.74, 2.6), (0.86, 0.4), (1, 0.9))


def studio(color="#FFFFFF", strength=0.5, bands=BANDS):
    """Ambient light made of horizontal strips. Use it when there is metal: steel needs something to reflect."""
    tree, b = _world()
    n, link = tree.nodes, tree.links.new
    where, split, fit = n.new("ShaderNodeTexCoord"), n.new("ShaderNodeSeparateXYZ"), n.new("ShaderNodeMapRange")
    ramp = n.new("ShaderNodeValToRGB")
    fit.inputs[1].default_value = -1
    ramp.color_ramp.interpolation = "EASE"
    stops = ramp.color_ramp.elements
    while len(stops) < len(bands):
        stops.new(0.5)
    base = linear(color)
    for stop, (position, k) in zip(stops, bands):
        stop.position, stop.color = position, (base[0] * k, base[1] * k, base[2] * k, 1)
    link(where.outputs["Generated"], split.inputs[0])
    link(split.outputs[2], fit.inputs[0])
    link(fit.outputs[0], ramp.inputs[0])
    link(ramp.outputs[0], b.inputs[0])
    b.inputs[1].default_value = strength


def camera(loc, target, lens=70, ratio=1.6, fstop=0, ortho=0):
    """`ortho` is the width of the frame for flat lays seen from above."""
    want = float(os.environ.get("KIT_RATIO", ratio))
    if want > ratio:  # keep the height, open the sides
        lens, ortho, ratio = lens * ratio / want, ortho * want / ratio, want
    c = bpy.data.cameras.new("camera")
    c.lens = lens
    if ortho:
        c.type, c.ortho_scale = "ORTHO", ortho
    if fstop:
        c.dof.use_dof, c.dof.aperture_fstop = True, fstop
        c.dof.focus_distance = (Vector(target) - Vector(loc)).length
    o = scene.camera = _place(bpy.data.objects.new("camera", c))
    _aim(o, loc, target)
    scene["ratio"] = ratio


def _use_gpu():
    prefs = bpy.context.preferences.addons["cycles"].preferences
    for kind in ("OPTIX", "CUDA", "HIP", "METAL", "ONEAPI"):
        try:
            prefs.compute_device_type = kind
            prefs.get_devices()
        except TypeError:  # not built into this version of Blender
            continue
        if any(d.type == kind for d in prefs.devices):
            for d in prefs.devices:
                d.use = d.type == kind
            return True
    return False


def shoot(scenes, exposure=-0.7):
    """Runs the scene named after `--` and saves render/<scene>_<width>.png next to the scene file.

    "Khronos PBR Neutral" keeps brand colours close to their hex values, which filmic curves do not.
    """
    name, width, samples = sys.argv[sys.argv.index("--") + 1 :][:3]
    if name not in scenes:
        raise SystemExit(f"unknown scene {name!r}. Available: {', '.join(scenes)}")
    scenes[name]()
    r, cycles, view = scene.render, scene.cycles, scene.view_settings
    r.engine = "CYCLES"
    r.resolution_x, r.resolution_y = int(width), round(int(width) / scene["ratio"])
    cycles.samples, cycles.max_bounces, cycles.sample_clamp_indirect = int(samples), 8, 6
    cycles.use_denoising, cycles.denoiser = True, "OPENIMAGEDENOISE"
    cycles.device = "GPU" if _use_gpu() else "CPU"
    view.view_transform, view.look = "Khronos PBR Neutral", "None"
    view.exposure = scene.get("exposure", exposure)
    r.image_settings.file_format = "PNG"
    r.filepath = os.path.join(HERE, "render", f"{name}_{width}.png")
    bpy.ops.render.render(write_still=True)
    print("SAVED", r.filepath)
