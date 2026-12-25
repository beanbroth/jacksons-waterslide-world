# Shared by the scripts of this set: solids with bevels, painted by hex colour. z up, facing -y, metres
import math
import os

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

PAINTS = {}


# `slot` A or B takes one of the game's two tints
def paint(color, slot=None, gloss=0.55, glow=0.0):
    key = (color, slot, gloss, glow)
    if key not in PAINTS:
        m = bpy.data.materials.new("p")
        m.use_nodes = True
        rgb = [(int(color[i:i + 2], 16) / 255) ** 2 for i in (1, 3, 5)]
        m.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (*rgb, 1)
        m["gloss"], m["glow"] = gloss, glow
        if slot:
            m["slot"] = slot
        PAINTS[key] = m
    return PAINTS[key]


def place(at=(0, 0, 0), turn=(0, 0, 0), scale=(1, 1, 1)):
    if not hasattr(scale, "__len__"):
        scale = (scale,) * 3
    return Matrix.LocRotScale(Vector(at), Euler([math.radians(a) for a in turn]), Vector(scale))


def put(mesh, paints, at):
    for p in paints:
        mesh.materials.append(p)
    obj = bpy.data.objects.new("part", mesh)
    obj.matrix_world = at
    bpy.context.scene.collection.objects.link(obj)
    return obj


def solid(bm, paints, at=Matrix()):
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new("part")
    bm.to_mesh(mesh)
    bm.free()
    return put(mesh, paints if isinstance(paints, (list, tuple)) else [paints], at)


def box(size, paints, at=Matrix(), bevel=0.04, steps=1, taper=1.0):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1)
    for v in bm.verts:
        wide = taper if v.co.z > 0 else 1.0
        v.co = Vector((v.co.x * size[0] * wide, v.co.y * size[1] * wide, v.co.z * size[2]))
    if bevel:
        bmesh.ops.bevel(bm, geom=bm.edges[:], offset=bevel, segments=steps, affect="EDGES", profile=0.5)
    return solid(bm, paints, at)


# Turned round z. `profile` is (radius, height) from bottom to top. `paints` is one, or one for each step of the profile.
# `lobes` pulls the sides in and out, as a pumpkin's
def lathe(profile, paints, at=Matrix(), sides=16, lobes=(0, 0.0), start=0.0):
    many = isinstance(paints, (list, tuple))
    slots = list(dict.fromkeys(paints)) if many else [paints]
    bm = bmesh.new()
    rings = []
    for r, z in profile:
        if r <= 1e-5:
            rings.append([bm.verts.new((0, 0, z))])
            continue
        ring = []
        for i in range(sides):
            a = (i + start) / sides * math.tau
            k = r * (1 + lobes[1] * (abs(math.cos(a * lobes[0] * 0.5)) - 0.6)) if lobes[0] else r
            ring.append(bm.verts.new((k * math.sin(a), -k * math.cos(a), z)))
        rings.append(ring)
    for n, (low, high) in enumerate(zip(rings, rings[1:])):
        kind = slots.index(paints[n]) if many else 0
        for i in range(sides):
            j = (i + 1) % sides
            around = [low[i % len(low)], low[j % len(low)], high[j % len(high)], high[i % len(high)]]
            around = list(dict.fromkeys(around))
            if len(around) > 2:
                bm.faces.new(around).material_index = kind
    for ring, end in ((rings[0], True), (rings[-1], False)):
        if len(ring) > 1:
            bm.faces.new(ring).material_index = (slots.index(paints[0 if end else -1]) if many else 0)
    return solid(bm, slots, at)


def ball(radii, paints, at=Matrix(), sides=12, rings=8):
    if not hasattr(radii, "__len__"):
        radii = (radii,) * 3
    profile = [(math.sin(math.pi * i / rings), -math.cos(math.pi * i / rings)) for i in range(rings + 1)]
    profile[0], profile[-1] = (0, -1), (0, 1)
    return lathe(profile, paints, at @ Matrix.Diagonal((*radii, 1)), sides)


# A round rod along `points`. `radius` is a number or a function of the share along, `paints` go round in turn
def tube(points, radius, paints, at=Matrix(), sides=8, closed=False, squash=1.0):
    points = [Vector(p) for p in points]
    slots = paints if isinstance(paints, (list, tuple)) else [paints]
    size = radius if callable(radius) else (lambda t: radius)
    bm, rings, count = bmesh.new(), [], len(points)
    up = None
    for i, p in enumerate(points):
        before = points[i - 1] if i or closed else p
        after = points[(i + 1) % count] if i + 1 < count or closed else p
        along = (after - before).normalized()
        if up is None:
            up = along.orthogonal().normalized()
        side = along.cross(up).normalized()
        up = side.cross(along).normalized()
        r = size(i / max(count - 1, 1))
        rings.append([bm.verts.new(p + (side * math.cos(a) + up * math.sin(a) * squash) * r)
                      for a in (k / sides * math.tau for k in range(sides))])
    # A closed loop's last ring may have turned against its first
    twist = 0
    if closed:
        twist = min(range(sides), key=lambda k: sum((rings[-1][i].co - points[-1] - rings[0][(i + k) % sides].co + points[0]).length for i in range(sides)))
    for i in range(count if closed else count - 1):
        a, b = rings[i], rings[(i + 1) % count]
        by = twist if i + 1 == count else 0
        for k in range(sides):
            face = bm.faces.new((a[k], a[(k + 1) % sides], b[(k + 1 + by) % sides], b[(k + by) % sides]))
            face.material_index = i % len(slots)
    if not closed:
        bm.faces.new(rings[0])
        bm.faces.new(rings[-1]).material_index = (count - 2) % len(slots)
    return solid(bm, slots, at)


def ring(major, minor, paints, at=Matrix(), steps=16, sides=8, squash=1.0):
    points = [(major * math.sin(i / steps * math.tau), -major * math.cos(i / steps * math.tau), 0) for i in range(steps)]
    return tube(points, minor, paints, at, sides, True, squash)


# An outline in x and z pulled `depth` along y, its front and back edges cut off by `bevel`
def slab(outline, depth, paints, at=Matrix(), bevel=0.02, steps=1):
    bm = bmesh.new()
    front = bm.faces.new([bm.verts.new((x, -depth / 2, z)) for x, z in outline])
    pulled = bmesh.ops.extrude_face_region(bm, geom=[front])
    bmesh.ops.translate(bm, vec=(0, depth, 0), verts=[v for v in pulled["geom"] if isinstance(v, bmesh.types.BMVert)])
    if bevel:
        bm.edges.ensure_lookup_table()
        rims = [e for e in bm.edges if abs(e.verts[0].co.y - e.verts[1].co.y) < 1e-6]
        bmesh.ops.bevel(bm, geom=rims, offset=bevel, segments=steps, affect="EDGES", profile=0.5)
    return solid(bm, paints, at)


def disc(radius, count=20, middle=(0, 0)):
    return [(middle[0] + radius * math.sin(i / count * math.tau), middle[1] + radius * math.cos(i / count * math.tau)) for i in range(count)]


def star(outer, inner, points=5, blunt=0.0):
    out = []
    for i in range(points * 2):
        a = i / points * math.pi
        r = inner if i % 2 else outer
        if blunt and not i % 2:
            out += [(r * math.sin(a + k), r * math.cos(a + k)) for k in (-blunt, blunt)]
        else:
            out.append((r * math.sin(a), r * math.cos(a)))
    return out


# Words standing up along x, facing -y, centred on `at`
def words(text, size, depth, paints, at=Matrix(), bevel=0.0, detail=2):
    curve = bpy.data.curves.new("words", "FONT")
    curve.font = bpy.data.fonts.load(os.path.abspath("art/models/props/letters.ttf"), check_existing=True)
    curve.body, curve.size, curve.extrude = text, size, depth / 2
    curve.align_x, curve.align_y = "CENTER", "CENTER"
    curve.resolution_u, curve.bevel_depth, curve.bevel_resolution = detail, bevel, 0
    obj = bpy.data.objects.new("words", curve)
    curve.materials.append(paints)
    obj.matrix_world = at @ Matrix.Rotation(math.radians(90), 4, "X")
    bpy.context.scene.collection.objects.link(obj)
    return obj


