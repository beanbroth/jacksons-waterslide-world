# The landmarks and decorations nobody gives away, one function each, named by the recipe. Metres, z up, facing -y
import math
import random
from mathutils import Matrix, Vector

TAU = math.tau
rng = random.Random(7)
parts = {}


def paint(name, color, gloss=0.2, glow=0.0, slot="fixed"):
    entry.setdefault("paint", {}).setdefault(name, {"color": color, "gloss": gloss, "glow": glow, "slot": slot})
    return name


SNOW = paint("snow", "#f6f9ff", 0.1)
WHITE = paint("white", "#ffffff", 0.4)
RED = paint("red", "#e3202c", 0.6)
GOLD = paint("gold", "#ffc233", 0.9, 0.12)
BLACK = paint("black", "#2c2a35", 0.6)
WOOD = paint("wood", "#a3683a", 0.1)
SKIN = paint("skin", "#f2b98c", 0.2)
A = paint("a", "#ffffff", 0.5, 0, "A")
B = paint("b", "#ffffff", 0.5, 0, "B")
BULBS = [paint(f"bulb{i}", c, 0.4, 0.9) for i, c in enumerate(["#ff3b3b", "#ffd23f", "#46e06a", "#4fa8ff", "#ff7ad1", "#ff9a2e"])]


def add(points, faces, color, at=Matrix()):
    verts, all_faces = parts.setdefault(color, ([], []))
    first = len(verts)
    verts += [at @ Vector(p) for p in points]
    all_faces += [[first + i for i in f] for f in faces]


def finish():
    for color, (verts, faces) in parts.items():
        mesh = bpy.data.meshes.new(color)
        mesh.from_pydata(verts, [], faces)
        mesh.materials.append(bpy.data.materials.new(color))
        bpy.context.scene.collection.objects.link(bpy.data.objects.new(color, mesh))


def move(x=0.0, y=0.0, z=0.0, turn=0.0, tilt=0.0, scale=1.0):
    return Matrix.Translation((x, y, z)) @ Matrix.Rotation(turn, 4, "Z") @ Matrix.Rotation(tilt, 4, "X") @ Matrix.Scale(scale, 4)


# `sides` leaves faces out: b(ottom) u(p) f(ront) k (back) l(eft) r(ight)
def box(center, size, color, at=Matrix(), sides="bufklr", top=1.0):
    (x, y, z), (w, d, h) = center, (s / 2 for s in size)
    p = [(x + i * w * (top if k > 0 else 1), y + j * d * (top if k > 0 else 1), z + k * h) for k in (-1, 1) for j in (-1, 1) for i in (-1, 1)]
    faces = {"b": (0, 2, 3, 1), "u": (4, 5, 7, 6), "f": (0, 1, 5, 4), "k": (2, 6, 7, 3), "l": (0, 4, 6, 2), "r": (1, 3, 7, 5)}
    add(p, [faces[s] for s in sides], color, at)


# Turned round z: (radius, height) from the bottom up. A list of colours takes turns round the sides
def lathe(profile, sides, color, at=Matrix(), turn=0.0):
    colors = color if isinstance(color, list) else [color]
    for n, c in enumerate(colors):
        for (r0, z0), (r1, z1) in zip(profile, profile[1:]):
            faces, points = [], []
            for i in range(n, sides, len(colors)):
                a, b = (turn + (i + k) * TAU / sides for k in (0, 1))
                ring = [(math.cos(a) * r0, math.sin(a) * r0, z0), (math.cos(b) * r0, math.sin(b) * r0, z0), (math.cos(b) * r1, math.sin(b) * r1, z1), (math.cos(a) * r1, math.sin(a) * r1, z1)]
                keep = [p for k, p in enumerate(ring) if not (r0 < 1e-6 and k == 1) and not (r1 < 1e-6 and k == 3)]
                faces.append([len(points) + k for k in range(len(keep))])
                points += keep
            add(points, faces, c, at)


def ball(center, r, color, sides=8, rings=5, at=Matrix(), tall=1.0):
    arc = [(r * math.sin(i * math.pi / rings), -r * tall * math.cos(i * math.pi / rings)) for i in range(rings + 1)]
    lathe(arc, sides, color, at @ Matrix.Translation(center))


def beam(a, b, wide, color, sides=4, at=Matrix(), thin=None):
    a, b = Vector(a), Vector(b)
    turn = (b - a).to_track_quat("Z", "Y").to_matrix().to_4x4()
    lathe([(wide / 2, 0), ((thin or wide) / 2, (b - a).length)], sides, color, at @ Matrix.Translation(a) @ turn, TAU / 8)


# A square tube bent round a circle about the y axis
def hoop(r, y, wide, color, sides=24, at=Matrix()):
    lathe([(r - wide, y - wide), (r + wide, y - wide), (r + wide, y + wide), (r - wide, y + wide), (r - wide, y - wide)], sides, color, at @ Matrix.Rotation(math.pi / 2, 4, "X"))


# A small light: a pyramid standing out along `out`
def bulb(at, out, r, color):
    turn = Vector(out).to_track_quat("Z", "Y").to_matrix().to_4x4()
    lathe([(r, 0), (0, r * 1.3)], 4, color, Matrix.Translation(at) @ turn)


def words(text, size, center, color, depth=0.0, at=Matrix()):
    curve = bpy.data.curves.new("words", "FONT")
    curve.body, curve.size, curve.align_x, curve.align_y, curve.resolution_u = text, size, "CENTER", "CENTER", 2
    curve.offset = size * 0.03
    curve.extrude = depth
    obj = bpy.data.objects.new("words", curve)
    mesh = bpy.data.meshes.new_from_object(obj)
    stand = at @ Matrix.Translation(center) @ Matrix.Rotation(math.pi / 2, 4, "X")
    add([v.co for v in mesh.vertices], [list(p.vertices) for p in mesh.polygons], color, stand)


def star(center, r, thick, color, points=5, inner=0.42, at=Matrix()):
    rim = [((r if i % 2 == 0 else r * inner) * math.sin(i * math.pi / points), 0, (r if i % 2 == 0 else r * inner) * math.cos(i * math.pi / points)) for i in range(points * 2)]
    n = len(rim)
    p = rim + [(0, -thick, 0), (0, thick, 0)]
    add(p, [((i + 1) % n, i, n) for i in range(n)] + [(i, (i + 1) % n, n + 1) for i in range(n)], color, at @ Matrix.Translation(center))


# The Rockefeller Center tree: a dense spruce, thousands of lights and a star of crystal spikes
def xmas_tree():
    dark, light = paint("spruce", "#0f7a45", 0.1), paint("tips", "#2fb062", 0.1)
    tiers, sides = 10, 16
    z, step = 1.6, 2.55
    for t in range(tiers):
        share = 1 - t / tiers
        r = 7.4 * share ** 0.92 + 0.55
        hem = [(r * (1.0 if i % 2 else 0.84) * rng.uniform(0.95, 1.05), i * TAU / sides + t * 0.4) for i in range(sides)]
        out = [(q * math.cos(a), q * math.sin(a), z + (0.0 if i % 2 else 0.55)) for i, (q, a) in enumerate(hem)]
        mid = [(q * 0.72 * math.cos(a), q * 0.72 * math.sin(a), z + step * 0.62) for q, a in hem]
        top = [(q * 0.2 * math.cos(a), q * 0.2 * math.sin(a), z + step * 1.55) for q, a in hem]
        n = sides
        add(out + mid, [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], light)
        add(mid + top, [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], dark)
        add(out + [(0, 0, z + 1.1)], [((i + 1) % n, i, n) for i in range(n)], dark)
        for k in range(round(5 + 19 * share)):
            a = k * TAU / round(5 + 19 * share) + t * 0.7
            for lift, wide in ((0.12, 0.9), (0.55, 0.76)):
                if lift > 0.3 and k % 2:
                    continue
                q = r * wide
                out_way = (math.cos(a), math.sin(a), 0.5)
                bulb((q * math.cos(a), q * math.sin(a), z + step * lift + 0.35), out_way, 0.31, BULBS[(k * 5 + t * 2 + (lift > 0.3)) % 6])
        z += step
    lathe([(0.9, 0), (0.7, 3)], 8, WOOD)
    glow = paint("star", "#ffe98a", 1.0, 0.95)
    top = z + 2.4
    for i in range(3):
        star((0, 0, 0), 2.5 if i == 0 else 1.7, 0.5, glow, 4 if i else 8, 0.32, move(0, 0, top, i * math.pi / 3 * 2 if i else 0))
    lathe([(0.12, z - 1.2), (0.12, top)], 5, GOLD)


# Ice, a gilded rail, and flags all the way round it
# The golden statue stands at its far side
def rink():
    points, faces = load(entry["statue"])
    low, high = (Vector(f(p[i] for p in points) for i in range(3)) for f in (min, max))
    foot = Vector(((low.x + high.x) / 2, (low.y + high.y) / 2, low.z))
    add([(p - foot) * 10.5 / (high.z - low.z) + Vector((0, 16.4, 0.4)) for p in points], faces, GOLD)
    ice, rail = paint("ice", "#bfe9ff", 0.9), paint("rail", "#ffffff", 0.3)
    n = 28
    oval = lambda r, z: [((r + 7) * math.cos(i * TAU / n), r * math.sin(i * TAU / n), z) for i in range(n)]
    add(oval(11, 0.3) + [(0, 0, 0.3)], [(i, (i + 1) % n, n) for i in range(n)], ice)
    walls = [oval(11, 0.3), oval(11, 1.5), oval(11.7, 1.5), oval(12.2, 0)]
    for k, (low, high) in enumerate(zip(walls, walls[1:])):
        add(low + high, [((i + 1) % n, i, n + i, n + (i + 1) % n) if k == 0 else (i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], GOLD if k == 1 else rail)
    flags = [RED, paint("blue", "#2c6bd8", 0.3), WHITE, paint("green", "#19a45b", 0.3), paint("yellow", "#ffce35", 0.3)]
    for i in range(0, n, 1):
        a = (i + 0.5) * TAU / n
        x, y = 20.3 * math.cos(a), 13.3 * math.sin(a)
        beam((x, y, 0), (x, y, 7), 0.16, WHITE, 3)
        c, d = flags[i % 5], flags[(i * 2 + 1) % 5]
        side = move(x, y, 0, a + 0.5)
        p = [(0, 0, 5.2), (1.1, 0.25, 5.0), (2.2, -0.1, 5.1), (0, 0, 6.8), (1.1, 0.25, 6.6), (2.2, -0.1, 6.7)]
        add(p, [(0, 1, 4, 3), (3, 4, 1, 0)], c, side)
        add(p, [(1, 2, 5, 4), (4, 5, 2, 1)], d if d != c else WHITE, side)


def nutcracker():
    blue = paint("trousers", "#ffffff", 0.4)
    lathe([(1.7, 0), (1.7, 0.5), (1.5, 0.6), (0, 0.6)], 10, paint("stand", "#1d8a4c", 0.5))
    for s in (-1, 1):
        lathe([(0.62, 0.6), (0.55, 1.9), (0.5, 1.9)], 8, BLACK, move(s * 0.62))
        box((s * 0.62, -0.45, 0.8), (0.8, 0.9, 0.4), BLACK)
        lathe([(0.5, 1.9), (0.62, 3.6)], 8, blue, move(s * 0.6))
        ball((s * 1.55, 0, 5.75), 0.6, GOLD, 8, 4, tall=0.6)
        lathe([(0.42, 3.7), (0.45, 5.6)], 7, A, move(s * 1.62))
        lathe([(0.48, 3.45), (0.5, 3.85)], 7, GOLD, move(s * 1.62))
        ball((s * 1.62, 0, 3.3), 0.36, WHITE, 6, 4)
    lathe([(1.25, 3.4), (1.2, 4.2), (1.35, 5.4), (1.05, 6.0), (0, 6.05)], 10, A)
    lathe([(1.27, 4.0), (1.27, 4.35)], 10, BLACK)
    box((0, -1.27, 4.17), (0.5, 0.12, 0.45), GOLD, sides="ufblr")
    for z in (4.7, 5.15, 5.6):
        for s in (-1, 1):
            bulb((s * 0.42, -1.22, z), (0, -1, 0), 0.15, GOLD)
    lathe([(0.8, 6.0), (0.95, 6.5), (0.95, 7.8)], 10, SKIN)
    lathe([(0.75, 5.5), (0.98, 6.1), (0.98, 6.55)], 10, WHITE, move(0, -0.12))
    box((0, -0.98, 6.75), (0.7, 0.2, 0.3), WHITE, sides="ufblr")
    box((0, -1.0, 6.72), (0.42, 0.24, 0.1), RED, sides="ufblr")
    box((0, -1.02, 7.05), (0.22, 0.3, 0.3), SKIN, sides="ufblr")
    for s in (-1, 1):
        box((s * 0.36, -0.94, 7.35), (0.2, 0.12, 0.28), BLACK, sides="ufblr")
        box((s * 0.36, -0.94, 7.62), (0.32, 0.12, 0.09), WHITE, sides="ufblr")
        ball((s * 0.6, -0.72, 6.98), 0.17, RED, 5, 3)
    lathe([(1.02, 7.75), (1.08, 8.05)], 10, GOLD)
    lathe([(1.0, 8.05), (1.15, 9.7), (0.9, 9.9), (0, 9.95)], 10, B)
    star((0, -1.12, 8.9), 0.45, 0.12, GOLD)
    lathe([(0.12, 9.9), (0.3, 10.4), (0.0, 11.1)], 6, WHITE)


def gift():
    box((0, 0, 0.42), (1, 1, 0.84), A, sides="fklr")
    box((0, 0, 0.92), (1.1, 1.1, 0.2), A, sides="bufklr")
    for turn in (0, math.pi / 2):
        box((0, 0, 0.51), (0.2, 1.13, 1.05), B, move(turn=turn), "ufk")
    for s in (-1, 1):
        lathe([(0.0, 0), (0.22, 0.25), (0.17, 0.46), (0, 0.48)], 6, B, move(0, 0, 1.0) @ Matrix.Rotation(s * 0.95, 4, "Y"))


# Lights strung across the street, a span of 24 m hung from its ends
def lights():
    at = lambda t: Vector((t * 12, 0, -2.4 * (1 - t * t)))
    n = 12
    for i in range(n):
        beam(at(-1 + 2 * i / n), at(-1 + 2 * (i + 1) / n), 0.09, BLACK, 3)
    for i in range(19):
        p = at(-1 + (i + 0.5) * 2 / 19)
        lathe([(0, -0.62), (0.24, -0.3), (0.1, 0)], 5, BULBS[i * 5 % 6], Matrix.Translation(p))


def wreath():
    leaf, dark = paint("leaf", "#1f9a50", 0.15), paint("leaf_dark", "#137a3d", 0.15)
    n = 16
    for i in range(n):
        a = i * TAU / n
        ball((math.cos(a), 0, math.sin(a)), 0.34 if i % 2 else 0.29, leaf if i % 2 else dark, 5, 3)
        if i % 3 == 0:
            bulb((math.cos(a) * 1.02, -0.27, math.sin(a) * 1.02), (0, -1, 0), 0.13, BULBS[i // 3 % 3])
    for s in (-1, 1):
        add([(0, -0.42, -0.95), (s * 0.75, -0.45, -0.6), (s * 0.75, -0.45, -1.3)], [(0, 1, 2) if s < 0 else (0, 2, 1)], RED)
        add([(0, -0.4, -0.95), (s * 0.5, -0.4, -1.95), (s * 0.12, -0.4, -1.95)], [(0, 1, 2) if s < 0 else (0, 2, 1)], RED)
    ball((0, -0.42, -0.95), 0.18, RED, 5, 3)


# Lies on a roof one metre square, stretched to fit it
# A snowed-in house of 10 m each way, to stretch over a real one: windows on its sides and all there is of it far off
def snowed_house():
    wall = paint("wall", "#ffffff", 0.2, 0, "A")
    entry["paint"][wall]["facade"] = "windows"
    box((0, 0, 4.65), (10.1, 9.3, 9.3), wall, sides="fklr")
    rim = lambda s, z: [(x * s, y * s, z) for x, y in ((-5, -3.8), (-3.8, -5), (3.8, -5), (5, -3.8), (5, 3.8), (3.8, 5), (-3.8, 5), (-5, 3.8))]
    low, high, top = rim(1.02, 9.3), rim(1.02, 9.8), rim(0.9, 10.1)
    for a, b in ((low, high), (high, top)):
        add(a + b, [(i, (i + 1) % 8, 8 + (i + 1) % 8, 8 + i) for i in range(8)], SNOW)
    add(top, [tuple(range(8))], SNOW)


def gingerbread_house():
    ginger, dark = paint("ginger", "#c8792f", 0.15), paint("ginger_dark", "#9c5520", 0.15)
    w, d, h, peak = 6, 7, 4.2, 8.2
    for y, face in ((-d / 2, 1), (d / 2, -1)):
        p = [(-w / 2, y, 0), (w / 2, y, 0), (w / 2, y, h), (0, y, peak), (-w / 2, y, h)]
        add(p, [(0, 1, 2, 3, 4)[::face]], ginger)
    for s in (-1, 1):
        box((s * w / 2, 0, h / 2), (0.02, d, h), ginger, sides="lr")
        slope = [(0, -d / 2 - 0.6, peak + 0.5), (0, d / 2 + 0.6, peak + 0.5), (s * (w / 2 + 0.9), d / 2 + 0.6, h - 0.75), (s * (w / 2 + 0.9), -d / 2 - 0.6, h - 0.75)]
        under = [(x, y, z - 0.55) for x, y, z in slope]
        order = (0, 3, 2, 1) if s < 0 else (0, 1, 2, 3)
        add(slope, [order[::-1]], SNOW)
        add(slope + under, [f if s > 0 else f[::-1] for f in ((4, 5, 6, 7), (3, 7, 6, 2), (0, 4, 7, 3), (1, 2, 6, 5))], SNOW)
        for i in range(4):
            for j in range(3):
                t = (j + 0.6) / 3.2
                bulb((s * (w / 2 + 0.9) * t, -d / 2 + 0.6 + i * 1.9, peak + 0.5 - (peak + 1.25 - h) * t), (s * 0.8, 0, 1), 0.32, BULBS[(i + j * 2) % 6])
        box((s * 1.75, -d / 2, 2.3), (1.1, 0.3, 1.2), paint("pane", "#ffe08a", 0.3, 0.8), sides="uf")
        box((s * w / 2, -d / 2, h / 2), (0.45, 0.45, h), WHITE, sides="fklr")
    box((0, -d / 2, 1.3), (1.5, 0.4, 2.6), dark, sides="uflr")
    star((0, -d / 2 - 0.1, 5.6), 0.8, 0.25, paint("candy", "#ff4f6d", 0.7))
    box((1.6, 1.6, 7.6), (1.2, 1.2, 2.6), dark, sides="fklr")
    box((1.6, 1.6, 9.0), (1.5, 1.5, 0.5), SNOW)


# Santa's sleigh with its sack, no one in it
def sleigh():
    side = [(-2.6, 1.0), (1.4, 0.9), (2.3, 1.5), (2.7, 2.5), (2.2, 2.7), (1.6, 2.0), (0.4, 1.9), (-1.2, 2.1), (-2.0, 3.3), (-2.9, 3.4)]
    n = len(side)
    for s in (-1, 1):
        cap = [(x, s * 1.15, z) for x, z in side]
        add(cap + [(-0.4, s * 1.15, 1.4)], [((i, (i + 1) % n, n) if s < 0 else ((i + 1) % n, i, n)) for i in range(n)], RED)
        path = [(-3.0, 0.25), (1.6, 0.2), (2.7, 0.6), (3.2, 1.4), (2.9, 2.0)]
        for a, b in zip(path, path[1:]):
            beam((a[0], s, a[1]), (b[0], s, b[1]), 0.2, GOLD)
        for x in (-1.8, 1.0):
            beam((x, s, 0.2), (x, s, 1.1), 0.16, GOLD, 3)
        for a, b in zip(side[5:], side[6:]):
            beam((a[0], s * 1.15, a[1]), (b[0], s * 1.15, b[1]), 0.2, GOLD, 4)
    for i in range(n):
        a, b = side[i], side[(i + 1) % n]
        if i not in (6, 5):
            add([(a[0], -1.15, a[1]), (a[0], 1.15, a[1]), (b[0], 1.15, b[1]), (b[0], -1.15, b[1])], [(0, 1, 2, 3)[::-1], (0, 1, 2, 3)], RED)
    ball((-1.4, 0, 2.6), 1.15, paint("sack", "#8d5b34", 0.05), 9, 5)
    for i, (x, y, z) in enumerate(((-1.0, -0.4, 3.6), (-1.7, 0.3, 3.75), (-0.7, 0.45, 3.4))):
        box((x, y, z), (0.7, 0.7, 0.7), BULBS[i], move(turn=0))
    # Two reindeer ahead of it, and Santa with the colours he came with
    for x, z in ((10.7, 0.95), (7.0, 0.6)):
        deer(move(x, 0, z, TAU / 4, scale=3.47))
    old = set(bpy.context.scene.objects)
    bpy.ops.import_scene.gltf(filepath=entry["santa"])
    bpy.context.view_layer.update()
    new = [o for o in bpy.context.scene.objects if o not in old]
    corners = [o.matrix_world @ Vector(c) for o in new if o.type == "MESH" for c in o.bound_box]
    low, high = (Vector(f(p[i] for p in corners) for i in range(3)) for f in (min, max))
    foot = Vector(((low.x + high.x) / 2, (low.y + high.y) / 2, low.z))
    seat = move(0.67, 0, 1.47, TAU / 4, scale=2.95 / (high.z - low.z)) @ Matrix.Translation(-foot)
    for o in new:
        if not o.parent:
            o.matrix_world = seat @ o.matrix_world


# Small people for crowds: a coat, legs, a head and a hat
def skater():
    for s in (-1, 1):
        box((s * 0.2, s * 0.16, 0.45), (0.3, 0.32, 0.9), BLACK, sides="fklr")
        box((s * 0.52, -0.12 * s, 1.35), (0.24, 0.3, 0.85), A, sides="ufklrb")
    box((0, 0, 1.35), (0.78, 0.42, 0.95), A, sides="ufklr")
    box((0, 0, 2.12), (0.5, 0.5, 0.55), SKIN, sides="fklr")
    box((0, 0, 2.45), (0.58, 0.58, 0.22), B, sides="ufklrb")
    for s in (-1, 1):
        box((s * 0.12, -0.25, 2.15), (0.07, 0.03, 0.12), BLACK, sides="f")


# The rim and spokes of the Wonder Wheel, turning about its middle. The cars are models of their own
def wonder_wheel():
    white, green = paint("steel", "#f4f7fb", 0.4), paint("trim", "#19a874", 0.4)
    for y in (-1.5, 1.5):
        hoop(20, y, 0.3, white, 24)
        hoop(13, y, 0.2, green, 16)
        for i in range(12):
            a = i * TAU / 12
            beam((0, y * 0.7, 0), (20 * math.cos(a), y, 20 * math.sin(a)), 0.36, white, 3)
            b = a + TAU / 24
            beam((13 * math.cos(a), y, 13 * math.sin(a)), (20 * math.cos(b), y, 20 * math.sin(b)), 0.22, green, 3)
    for i in range(24):
        a = i * TAU / 24
        beam((20 * math.cos(a), -1.5, 20 * math.sin(a)), (20 * math.cos(a), 1.5, 20 * math.sin(a)), 0.25, white, 3)
        bulb((20 * math.cos(a), -1.85, 20 * math.sin(a)), (0, -1, 0), 0.42, BULBS[i % 6])
    lathe([(3.2, -2.2), (3.2, 2.2), (0, 2.2)], 16, RED, Matrix.Rotation(math.pi / 2, 4, "X"))
    star((0, -2.3, 0), 2.7, 0.4, GOLD)


# Its legs and the sign that names it. The hub is 23 m up
def wonder_stand():
    blue = paint("legs", "#2f7fe0", 0.4)
    for y in (-3.4, 3.4):
        for x in (-11, 11):
            beam((x, y, 0), (0, y * 0.75, 23), 1.0, blue, 4, thin=0.7)
        beam((-6.2, y, 10), (6.2, y, 10), 0.5, blue)
    beam((0, -3, 23), (0, 3, 23), 1.2, GOLD, 6)
    box((0, 0, 0.5), (30, 13, 1), paint("deck", "#d9a467", 0.1), sides="ufklr")
    box((0, -4.6, 6.4), (23, 0.6, 4.2), RED)
    for x in (-10, 10):
        beam((x, -4.6, 0), (x, -4.6, 5), 0.5, WHITE)
    words("WONDER WHEEL", 3.1, (0, -5.0, 6.4), paint("letters", "#fff6d0", 0.4, 0.6))
    for i in range(12):
        for z in (4.5, 8.3):
            bulb((-11 + i * 2, -4.9, z), (0, -1, 0), 0.22, BULBS[1])
    for x in (-11.5, 11.5):
        box((x, -2.5, 2.6), (3.4, 3.4, 3.2), WHITE, sides="fklr")
        lathe([(3.2, 4.2), (0, 6.4)], 4, [RED, GOLD], move(x, -2.5), TAU / 8)


def wonder_car():
    box((0, 0, -2.1), (2.3, 1.9, 1.1), A, sides="bfklr")
    box((0, 0, -0.65), (2.6, 2.2, 0.3), B, top=0.7)
    for x in (-1, 1):
        for y in (-0.8, 0.8):
            beam((x, y, -1.6), (x, y, -0.7), 0.14, WHITE, 3)
    beam((0, 0, -0.6), (0, 0, 0), 0.2, WHITE, 3)


# The track of the Cyclone goes round an oval. Mirrored by `coaster` in src/world/piece.rs
def track(t):
    return Vector((42 * math.cos(t), 15 * math.sin(t), 15 + 9 * math.cos(t) + 5.5 * math.cos(3 * t + 0.6)))


def cyclone():
    white, rail = paint("timber", "#fbf6ea", 0.1), paint("rails", "#e2222e", 0.5)
    n = 40
    for i in range(n):
        t, u = i * TAU / n, (i + 1) * TAU / n
        p, q = track(t), track(u)
        out = Vector((math.cos(t) * 15, math.sin(t) * 42, 0)).normalized() * 1.3
        nxt = Vector((math.cos(u) * 15, math.sin(u) * 42, 0)).normalized() * 1.3
        for s in (-1, 1):
            beam(p + out * s, q + nxt * s, 0.42, rail, 3)
            foot = p + out * s * 1.5
            beam((foot.x, foot.y, 0), p + out * s - Vector((0, 0, 0.2)), 0.36, white, 3)
        beam(p - out * 1.15 - Vector((0, 0, 0.3)), p + out * 1.15 - Vector((0, 0, 0.3)), 0.34, white, 3)
        levels = int(p.z // 6)
        for k in range(levels + 1):
            z0, z1 = k * 6.0, min(k * 6.0 + 6.0, min(p.z, q.z) - 0.4)
            if z1 - z0 > 1.5:
                s = 1 if k % 2 else -1
                beam((p.x + out.x * s, p.y + out.y * s, z0), (q.x + nxt.x * s, q.y + nxt.y * s, z1), 0.24, white, 3)
                if z1 - z0 > 4 and i % 2 == 0:
                    beam((p.x + out.x, p.y + out.y, z1), (q.x + nxt.x, q.y + nxt.y, z1), 0.24, white, 3)
    for x in (8, 32):
        beam((x, -17.5, 0), (x, -17.5, 24), 0.7, white)
    box((20, -17.9, 20), (27, 0.6, 6.4), RED)
    words("CYCLONE", 5.6, (20, -18.3, 20), paint("letters", "#fff6d0", 0.4, 0.6))


def coaster_car():
    box((0, 0, 0.75), (1.7, 2.4, 0.8), A, sides="fklr")
    box((0, 0.95, 1.35), (1.7, 0.4, 0.9), A, sides="ufklr")
    box((0, 0, 0.7), (1.4, 2.2, 0.2), BLACK, sides="u")
    for s in (-1, 1):
        box((s * 0.4, 0.35, 1.5), (0.5, 0.4, 0.8), B if s > 0 else BULBS[3], sides="ufklr")
        box((s * 0.4, 0.35, 2.15), (0.42, 0.42, 0.45), SKIN, sides="ufklr")
        beam((s * 0.65, 0.3, 1.8), (s * 0.75, 0.2, 2.7), 0.16, SKIN, 3)


# The Parachute Jump, 76 m of red steel with a ring of arms at its top
def parachute_jump():
    steel, light = paint("tower", "#e8352f", 0.4), paint("arms", "#ff5d3a", 0.4)
    wide = lambda z: 5.6 * (1 - z / 76) ** 1.3 + 1.5
    corners = lambda z: [Vector((wide(z) * math.cos(TAU * (i + 0.5) / 4), wide(z) * math.sin(TAU * (i + 0.5) / 4), z)) for i in range(4)]
    levels = [0, 9, 18, 27, 36, 45, 54, 63, 71]
    for z0, z1 in zip(levels, levels[1:]):
        low, high = corners(z0), corners(z1)
        for i in range(4):
            j = (i + 1) % 4
            beam(low[i], high[i], 0.8, steel, 4)
            beam(low[i], high[j], 0.4, steel, 3)
            beam(low[j], high[i], 0.4, steel, 3)
            beam(high[i], high[j], 0.4, steel, 3)
    for i in range(12):
        a, b = i * TAU / 12, (i + 1) * TAU / 12
        tip = Vector((13 * math.cos(a), 13 * math.sin(a), 74))
        beam((1.2 * math.cos(a), 1.2 * math.sin(a), 71), tip, 0.5, light, 3)
        beam((0, 0, 78), tip, 0.25, light, 3)
        beam(tip, (13 * math.cos(b), 13 * math.sin(b), 74), 0.4, light, 3)
        bulb(tip, (0, 0, 1), 0.6, BULBS[i % 2 + 1])
    lathe([(1.4, 71), (1.4, 75), (0, 79)], 8, light)
    beam((0, 0, 78), (0, 0, 85), 0.4, WHITE, 4)
    add([(0, 0, 82), (4, 0, 82.6), (4, 0, 84.4), (0, 0, 85)], [(0, 1, 2, 3), (3, 2, 1, 0)], RED)
    lathe([(11, 0), (11, 1.2), (0, 1.2)], 12, paint("deck", "#d9a467", 0.1))


def chute():
    lathe([(4.2, 0), (3.7, 1.6), (2.2, 2.9), (0, 3.4)], 12, [A, B])
    lathe([(0, 3.0), (4.1, 0)], 12, B)
    for i in range(6):
        a = i * TAU / 6
        beam((4.1 * math.cos(a), 4.1 * math.sin(a), 0), (0.6 * math.cos(a), 0.6 * math.sin(a), -5), 0.08, WHITE, 3)
    box((0, 0, -5.4), (2.0, 0.8, 0.9), GOLD)
    for s in (-1, 1):
        box((s * 0.5, 0, -4.7), (0.5, 0.4, 0.8), BULBS[3 if s > 0 else 2], sides="ufklr")
        box((s * 0.5, 0, -4.1), (0.4, 0.4, 0.42), SKIN, sides="ufklr")


def horse(count):
    bpy.ops.import_scene.gltf(filepath=entry["horse"])
    found = next(o for o in bpy.context.scene.objects if o.name.startswith("Horse"))
    bpy.context.view_layer.update()
    thin = found.modifiers.new("thin", "DECIMATE")
    thin.ratio = count / sum(len(p.vertices) - 2 for p in found.data.polygons)
    weld = found.modifiers.new("weld", "WELD")
    weld.merge_threshold = 1e-4
    found.modifiers.move(1, 0)
    shape = found.evaluated_get(bpy.context.evaluated_depsgraph_get())
    mesh = bpy.data.meshes.new_from_object(shape)
    points = [found.matrix_world @ v.co for v in mesh.vertices]
    faces = [list(p.vertices) for p in mesh.polygons]
    for o in list(bpy.context.scene.objects):
        bpy.data.objects.remove(o)
    low = Vector(min(p[i] for p in points) for i in range(3))
    high = Vector(max(p[i] for p in points) for i in range(3))
    middle, tall = (low + high) / 2, high.z - low.z
    return [(p - middle) / tall for p in points], faces


def load(path, tilt=0.0):
    bpy.ops.import_scene.gltf(filepath=path)
    bpy.context.view_layer.update()
    points, faces = [], []
    for o in list(bpy.context.scene.objects):
        if o.type == "MESH":
            first = len(points)
            points += [Matrix.Rotation(tilt, 4, "X") @ o.matrix_world @ v.co for v in o.data.vertices]
            faces += [[first + v for v in f.vertices] for f in o.data.polygons]
        bpy.data.objects.remove(o)
    return points, faces


# The Google Data Arts elk came in one colour. A reindeer has pale antlers and belly and dark hooves. One metre long
def deer(at):
    points, faces = load(entry["elk"])
    low, high = (Vector(f(p[i] for p in points) for i in range(3)) for f in (min, max))
    size, foot = high - low, Vector(((low.x + high.x) / 2, (low.y + high.y) / 2, low.z))
    coats = [paint("fur", "#a9683a", 0.1), paint("pale", "#f0d9b8", 0.1), paint("hoof", "#4a3226", 0.2)]
    groups = {c: [] for c in coats}
    for f in faces:
        middle = sum((points[i] for i in f), Vector()) / len(f)
        z, y = (middle.z - low.z) / size.z, (middle.y - low.y) / size.y
        groups[coats[1] if z > 0.74 or (0.36 < z < 0.47 and y > 0.35) else coats[2] if z < 0.12 else coats[0]].append(f)
    points = [(p - foot) / max(size.x, size.y) for p in points]
    for color, some in groups.items():
        add(points, some, color, at)


def kite():
    p = [(0, 0, 2.6), (1.7, 0, 0.6), (0, 0, -2.6), (-1.7, 0, 0.6), (0, -0.35, 0.6)]
    for i, c in enumerate((A, B, A, B)):
        a, b = i, (i + 1) % 4
        add(p, [(a, b, 4) if i % 2 else (a, b, 4), (b, a, 4)], c)
    tail = [(0, 0, -2.6), (0.5, 0.1, -4.0), (-0.3, 0.3, -5.6), (0.4, 0.5, -7.2)]
    for i, (a, b) in enumerate(zip(tail, tail[1:])):
        beam(a, b, 0.08, WHITE, 3)
        for s in (-1, 1):
            q = Vector(b)
            tie = [q, q + Vector((s * 0.6, 0, 0.35)), q + Vector((s * 0.6, 0, -0.35))]
            add(tie, [(0, 1, 2), (2, 1, 0)], A if i % 2 else B)


def lifeguard_tower():
    teal, sun = paint("teal", "#22b5b0", 0.3), paint("sun", "#ff8a3c", 0.4)
    for x in (-1.6, 1.6):
        for y in (-1.4, 1.4):
            beam((x * 1.25, y * 1.25, 0), (x, y, 3), 0.28, WHITE)
    box((0, 0, 3.1), (4.6, 4.4, 0.25), WHITE)
    box((0, 0.5, 4.4), (3.2, 2.6, 2.4), teal, sides="fklr")
    box((0, -0.83, 4.7), (2.2, 0.1, 1.1), paint("glass", "#bfeaff", 0.9), sides="f")
    box((0, 0.1, 5.8), (4.4, 4.2, 0.5), sun, top=0.75)
    for x in (-2.15, 2.15):
        beam((x, -2.05, 3.2), (x, -2.05, 4.3), 0.14, WHITE, 3)
        beam((x, -2.05, 4.25), (x, 2.05, 4.25), 0.14, WHITE, 3)
    beam((-2.15, -2.05, 4.25), (2.15, -2.05, 4.25), 0.14, WHITE, 3)
    add([(-0.7, -2.2, 3.2), (0.7, -2.2, 3.2), (0.7, -5.4, 0), (-0.7, -5.4, 0)], [(3, 2, 1, 0), (0, 1, 2, 3)], sun)
    beam((1.4, 1.2, 6), (1.4, 1.2, 8), 0.1, WHITE, 3)
    add([(1.4, 1.2, 7.1), (2.6, 1.2, 7.5), (1.4, 1.2, 7.9)], [(0, 1, 2), (2, 1, 0)], RED)


# The old Central Park kind, with an acorn of glass on top
def lamp_post():
    iron = paint("iron", "#234a3c", 0.4)
    lathe([(0.55, 0), (0.55, 0.5), (0.3, 1.1), (0.2, 1.6), (0.15, 6.6), (0.4, 7.0)], 8, iron)
    lathe([(0.34, 7.0), (0.62, 7.7), (0.5, 8.4)], 8, paint("lit", "#ffe9a8", 0.3, 0.75))
    lathe([(0.66, 8.4), (0.3, 8.8), (0.08, 9.0), (0, 9.4)], 8, iron)


def merlons(at, wide, deep, stone, step=1.7):
    x, y, z = at
    for side, half, other in ((0, wide / 2, deep / 2), (1, deep / 2, wide / 2)):
        count = max(2, round(half * 2 / step))
        for i in range(count + 1):
            along = -half + half * 2 * i / count
            for s in (-1, 1):
                center = (x + along, y + s * other, z + 0.5) if side == 0 else (x + s * other, y + along, z + 0.5)
                box(center, (0.9, 0.9, 1.0), stone, sides="ufklr")


def arch_window(x, y, z, wide, tall, color):
    points = [(x - wide / 2, y, z), (x + wide / 2, y, z), (x + wide / 2, y, z + tall), (x, y, z + tall + wide * 0.7), (x - wide / 2, y, z + tall)]
    add(points, [(0, 1, 2, 3, 4)], color)


# Belvedere Castle: grey stone on its rock, a block with battlements, a tall tower and a round turret with a pointed roof
def belvedere():
    stone, pale, rock = paint("stone", "#c3b49c", 0.1), paint("pale", "#e6d8bd", 0.1), paint("rock", "#8d8078", 0.1)
    roof, glass = paint("slate", "#3f7f8c", 0.3), paint("glass", "#ffd98a", 0.7, 0.35)
    lathe([(19, -4), (18, 0.5), (15.5, 2.6), (13.5, 3)], 9, rock)
    lathe([(13.5, 3), (0, 3)], 9, paint("top", "#a59a86", 0.1))
    box((-2.5, 0, 8), (14, 9, 10), stone, sides="ufklr")
    box((-2.5, 0, 12.9), (14.8, 9.8, 0.7), pale)
    merlons((-2.5, 0, 13.2), 14, 9, pale)
    box((3.4, -0.6, 12), (6.4, 6.4, 18), stone, sides="ufklr")
    box((3.4, -0.6, 20.9), (7.3, 7.3, 0.8), pale)
    merlons((3.4, -0.6, 21.3), 6.6, 6.6, pale)
    lathe([(1.9, 3), (1.9, 24), (2.4, 24.6), (2.4, 25.4)], 10, stone, Matrix.Translation((6.2, -3.4, 0)))
    lathe([(2.8, 25.4), (0, 31.5)], 10, roof, Matrix.Translation((6.2, -3.4, 0)))
    lathe([(2.2, 3), (2.2, 15), (2.7, 15.4)], 10, stone, Matrix.Translation((-9.2, -3.2, 0)))
    lathe([(3.0, 15.4), (0, 20.5)], 10, roof, Matrix.Translation((-9.2, -3.2, 0)))
    for x in (-6.2, -3.2, -0.6):
        arch_window(x, -4.54, 8.4, 1.4, 2.2, glass)
    arch_window(-3.2, -4.54, 3, 2.2, 3.0, paint("door", "#6b4226", 0.2))
    for z in (7.5, 12.2, 16.6):
        arch_window(3.0, -3.84, z, 1.3, 1.9, glass)
    beam((3.4, -0.6, 21), (3.4, -0.6, 29), 0.25, WHITE, 4)
    add([(3.4, -0.6, 26.4), (7.4, -0.6, 27.2), (3.4, -0.6, 28.8)], [(0, 1, 2), (2, 1, 0)], RED)


def carousel():
    cream, pink = paint("cream", "#fff3d8", 0.3), paint("rose", "#ff6f91", 0.5)
    points, faces = horse(150)
    lathe([(8.2, 0), (8.2, 0.9), (7.6, 1.1), (0, 1.1)], 16, [pink, cream])
    lathe([(2.2, 1.1), (2.2, 7.1)], 8, [GOLD, cream])
    lathe([(8.9, 6.9), (9.0, 8.2)], 16, [GOLD, RED])
    lathe([(9.0, 8.2), (3.0, 11.0), (0, 12.4)], 16, [RED, WHITE])
    lathe([(0, 7.1), (8.9, 7.1)], 16, cream)
    lathe([(0.7, 12.2), (0, 14.2)], 6, GOLD)
    for i in range(16):
        a = i * TAU / 16
        bulb((9.05 * math.cos(a), 9.05 * math.sin(a), 7.55), (math.cos(a), math.sin(a), 0), 0.3, BULBS[1])
    coats = [WHITE, paint("bay", "#c8803e", 0.4), paint("sky", "#7cc7ff", 0.4), WHITE, paint("lilac", "#c79bff", 0.4), paint("cocoa", "#8a5630", 0.4)]
    for i in range(6):
        a = i * TAU / 6
        at = move(5.9 * math.cos(a), 5.9 * math.sin(a), 3.2 + (0.5 if i % 2 else 0), a + math.pi)
        add(points, faces, coats[i], at @ Matrix.Scale(3.0, 4))
        beam((5.9 * math.cos(a), 5.9 * math.sin(a), 1.1), (5.9 * math.cos(a), 5.9 * math.sin(a), 7.1), 0.16, GOLD, 3)


# A big inflatable for the beach: a ring with a long neck and a head
def swimmer():
    body, beak, tip = A, B, BLACK
    lathe([(1.35 + 0.95 * math.cos(a), 0.95 * math.sin(a)) for a in (i * TAU / 8 for i in range(9))], 14, body, move(0, 0, 0.95))
    path = [(-1.9, 1.0, 0.75), (-2.35, 2.4, 0.62), (-1.95, 3.7, 0.52), (-1.75, 4.7, 0.5), (-2.1, 5.5, 0.52)]
    for (y0, z0, r0), (y1, z1, r1) in zip(path, path[1:]):
        beam((0, y0, z0), (0, y1, z1), r0 * 2, body, 8, thin=r1 * 2)
    ball((0, -2.35, 5.65), 0.85, body, 9, 6)
    beam((0, -2.9, 5.6), (0, -4.0, 5.1), 0.75, beak, 6, thin=0.45)
    ball((0, -4.05, 5.05), 0.28, tip, 6, 4)
    for s in (-1, 1):
        ball((s * 0.68, -2.75, 5.95), 0.17, BLACK, 5, 3)
        ball((s * 1.75, 0.5, 2.0), 1.0, body, 7, 4, tall=0.75)
    ball((0, 2.2, 2.0), 0.6, body, 6, 4)


globals()[entry["name"]]()
finish()
