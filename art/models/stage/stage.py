# The title stage's three models, by the name in the recipe. Metres, z up, the camera looks along +y
import math
import random
from mathutils import Matrix, Vector

TAU = math.tau
rng = random.Random(4)


def paint(name, color, gloss=0.2, glow=0.0, slot="fixed"):
    if name not in bpy.data.materials:
        material = bpy.data.materials.new(name)
        material.use_nodes = True
        body = next(n for n in material.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        body.inputs["Base Color"].default_value = (*((int(color[i:i + 2], 16) / 255) ** 2 for i in (1, 3, 5)), 1)
        entry.setdefault("paint", {})[name] = {"gloss": gloss, "glow": glow, "slot": slot}
    return bpy.data.materials[name]


SNOW = paint("snow", "#f3f7ff", 0.25)
RED = paint("red", "#e4262f", 0.7)
WHITE = paint("white", "#ffffff", 0.6)
GOLD = paint("gold", "#ffc93c", 0.9, 0.15)
WOOD = paint("wood", "#9a6238", 0.15)


def mesh(points, faces, material, at=Matrix()):
    data = bpy.data.meshes.new("m")
    data.from_pydata([at @ Vector(p) for p in points], [], faces)
    data.materials.append(material)
    obj = bpy.data.objects.new("m", data)
    bpy.context.scene.collection.objects.link(obj)


def move(x=0, y=0, z=0, turn=0.0, scale=1.0):
    return Matrix.Translation((x, y, z)) @ Matrix.Rotation(turn, 4, "Z") @ Matrix.Scale(scale, 4)


def box(center, size, material, at=Matrix(), sides="blrftu"):
    (x, y, z), (w, d, h) = center, (s / 2 for s in size)
    p = [(x + i * w, y + j * d, z + k * h) for k in (-1, 1) for j in (-1, 1) for i in (-1, 1)]
    faces = {"u": (0, 2, 3, 1), "t": (4, 5, 7, 6), "f": (0, 1, 5, 4), "b": (2, 6, 7, 3), "l": (0, 4, 6, 2), "r": (1, 3, 7, 5)}
    mesh(p, [faces[s] for s in sides], material, at)


# Turned round z. The profile is (radius, height) from the bottom up on the outside
def lathe(profile, sides, material, at=Matrix(), start=0.0):
    points, faces, rings = [], [], []
    for r, z in profile:
        if r < 1e-5:
            rings.append([len(points)] * sides)
            points.append((0, 0, z))
        else:
            rings.append([len(points) + i for i in range(sides)])
            points += [(r * math.cos(TAU * i / sides + start), r * math.sin(TAU * i / sides + start), z) for i in range(sides)]
    for low, high in zip(rings, rings[1:]):
        for i in range(sides):
            j = (i + 1) % sides
            face = list(dict.fromkeys((low[i], low[j], high[j], high[i])))
            if len(face) > 2:
                faces.append(face)
    mesh(points, faces, material, at)


def ball(center, radii, material, sides=10, rows=6, at=Matrix()):
    radii = radii if isinstance(radii, tuple) else (radii,) * 3
    place = at @ Matrix.Translation(center) @ Matrix.Diagonal((*radii, 1))
    lathe([(math.sin(math.pi * i / rows), -math.cos(math.pi * i / rows)) for i in range(rows + 1)], sides, material, place)


def present(at, size, paper, ribbon):
    w, d, h = size
    box((0, 0, h * 0.42), (w, d, h * 0.84), paper, at, "blrf")
    box((0, 0, h * 0.88), (w * 1.08, d * 1.08, h * 0.24), paper, at)
    box((0, 0, h * 0.505), (w * 0.2, d * 1.12, h * 1.01), ribbon, at, "ftb")
    box((0, 0, h * 0.505), (w * 1.12, d * 0.2, h * 1.01), ribbon, at, "ltr")
    for side in (-1, 1):
        ball((side * w * 0.2, 0, h * 1.08), (w * 0.2, w * 0.09, w * 0.12), ribbon, 6, 4, at)


def tree():
    leaves = [paint("leaf", "#1c9a55", 0.3), paint("leaf2", "#26b062", 0.3)]
    baubles = [RED, GOLD]
    tiers, tips = 7, 11
    lathe([(0.17, 0), (0.15, 0.6)], 7, WOOD)
    lathe([(0, 0.05), (0.95, 0.0), (0.8, 0.1), (0.2, 0.2)], 16, RED)
    lathe([(0.9, 0.0), (1.02, 0.03), (0.98, 0.1), (0.86, 0.1)], 16, WHITE)
    for t in range(tiers):
        u = t / (tiers - 1)
        wide, low, tall = 1.42 * (1 - u) ** 0.9 + 0.3, 0.42 + 3.05 * u ** 0.93, 1.15 - 0.3 * u
        turn = t * 0.41
        count = max(6, round(tips * (1 - 0.45 * u)))

        def ring(share, lift, jag):
            out = []
            for i in range(count * 2):
                far = 1.0 if i % 2 == 0 else 1 - jag
                drop = -0.07 * share if i % 2 == 0 else 0.05
                angle = TAU * i / (count * 2) + turn
                out.append((math.cos(angle) * wide * share * far, math.sin(angle) * wide * share * far, low + lift + drop))
            return out

        n = count * 2
        rows = [ring(0.25, 0.1, 0), ring(1.0, 0.0, 0.2), ring(0.62, tall * 0.33, 0.08)]
        points = [p for row in rows for p in row] + [(0, 0, low + tall)]
        faces = [(r * n + (i + 1) % n, r * n + i, (r + 1) * n + i, (r + 1) * n + (i + 1) % n)[::-1] for r in range(2) for i in range(n)]
        faces += [(2 * n + i, 2 * n + (i + 1) % n, 3 * n) for i in range(n)]
        mesh(points, faces, leaves[t % 2])
        # Snow lies along the tips of the boughs
        edge, inner = ring(1.02, 0.045, 0.21), ring(0.8, tall * 0.17 + 0.05, 0.34)
        under = [(x * 0.97, y * 0.97, z - 0.07) for x, y, z in edge]
        points = under + edge + inner
        faces = [(r * n + i, r * n + (i + 1) % n, (r + 1) * n + (i + 1) % n, (r + 1) * n + i) for r in range(2) for i in range(n)]
        mesh(points, faces, SNOW)
        for i in range(count):
            angle = TAU * (i + 0.5) / count + turn
            if math.sin(angle) < 0.55:
                far = wide * 0.86
                ball((math.cos(angle) * far, math.sin(angle) * far, low - 0.08), 0.105 - 0.03 * u, baubles[(i + t) % 2], 7, 4)
    top = 0.42 + 3.05 + 0.85
    star = paint("star", "#ffd84a", 0.8, 0.9)
    points = [(0, -0.13, 0), (0, 0.13, 0)]
    points += [(math.sin(TAU * i / 10) * (0.36 if i % 2 == 0 else 0.17), 0, math.cos(TAU * i / 10) * (0.36 if i % 2 == 0 else 0.17)) for i in range(10)]
    faces = [(0, 2 + (i + 1) % 10, 2 + i) for i in range(10)] + [(1, 2 + i, 2 + (i + 1) % 10) for i in range(10)]
    mesh(points, faces, star, move(z=top + 0.22))
    green = paint("paper", "#2f8f63", 0.4)
    present(move(-0.85, -1.0, 0, 0.35), (0.56, 0.56, 0.48), RED, WHITE)
    present(move(-0.1, -1.4, 0, -0.25), (0.6, 0.44, 0.32), green, GOLD)


def deck():
    brick = paint("brick", "#a06a68", 0.1)
    floor = -0.2
    lathe([(8.5, floor), (3.0, floor + 0.02), (1.6, floor + 0.05), (0, floor + 0.05)], 28, SNOW, move(0, -1))
    # The round stand
    lathe([(1.22, floor), (1.22, -0.03), (1.17, 0.0)], 36, RED)
    lathe([(1.17, 0.0), (0.98, 0.006)], 36, WHITE)
    lathe([(0.98, 0.006), (0, 0.006)], 36, SNOW)
    for x, y, r, h in ((-4.4, 2.6, 1.5, 0.36), (5.6, 2.2, 1.3, 0.42), (0.4, 3.7, 1.3, 0.2)):
        lathe([(1, 0), (0.86, 0.5), (0.5, 0.87), (0, 1)], 14, SNOW, Matrix.Translation((x, y, floor)) @ Matrix.Diagonal((r, r * 0.8, h, 1)))
    # The parapet round the roof, deep in snow. One mesh, since boxes that overlap at the corners would flicker
    count, reach = 11, Vector((6.2, 4.4, 0))
    turns = [math.pi * (0.02 + 0.96 * k / count) for k in range(count + 1)]
    corners = [Vector((math.cos(t) * reach.x, math.sin(t) * reach.y, 0)) for t in turns]
    out = [Vector((math.cos(t) * reach.y, math.sin(t) * reach.x, 0)).normalized() * 0.15 for t in turns]
    points = [c + o * side + Vector((0, 0, z)) for c, o in zip(corners, out) for side, z in ((-1, -0.28), (-1, 0.32), (1, 0.32), (1, -0.28))]
    ring = [(4 * k, 4 * k + 4) for k in range(count)]
    mesh(points, [(q + n, p + n, p + n + 1, q + n + 1) for p, q in ring for n in range(3)], brick)
    for p, q in zip(corners, corners[1:]):
        along = q - p
        at = Matrix.Translation((p + q) / 2 + Vector((0, 0, 0.32))) @ Matrix.Rotation(math.atan2(along.y, along.x), 4, "Z")
        lathe([(0.26, 0.0), (0.27, 0.08), (0.17, 0.2), (0, 0.23)], 8, SNOW, at @ Matrix.Diagonal((along.length * 1.95, 1, 1, 1)))


# A quiet town far off: pale blocks with a window lit here and there, low on the left where the menu is
def skyline():
    walls = [paint(f"wall{i}", c, 0.05) for i, c in enumerate(["#aeb4dc", "#b9b6dc", "#a3add6"])]
    away = paint("away", "#bcc3e6", 0.05)
    lit = paint("window", "#ffe2a8", 0.2, 0.55)
    points, faces = [], []
    base, eye = -16.0, Vector((-0.5, -5, 1.2))

    def block(turn, far, w, top, wall, windows):
        a = math.radians(turn)
        x, y, high = eye.x + math.sin(a) * far, eye.y + math.cos(a) * far, eye.z + math.tan(math.radians(top)) * far
        inner = "l" if x > eye.x else "r"
        box((x, y, (base + high) / 2), (w, w * 0.8, high - base), wall, sides="f" + inner)
        box((x, y, high + 0.15), (w + 0.4, w * 0.8 + 0.4, 0.5), SNOW, sides="ft" + inner)
        for _ in range(windows):
            left, low = x - w / 2 + rng.uniform(0.12, 0.76) * w, rng.uniform(eye.z - 3, high - 2.5)
            first, front = len(points), y - w * 0.4 - 0.06
            points.extend([(left, front, low), (left + 0.9, front, low), (left + 0.9, front, low + 1.2), (left, front, low + 1.2)])
            faces.append((first, first + 1, first + 2, first + 3))
        return x, y, high

    for i, (turn, w, top) in enumerate([(-44, 13, 2.2), (-33, 12, 3.4), (-23, 11, 2.4), (-13, 10, 3.2), (-4, 9, 2.6), (6, 10, 4.4), (17, 11, 3.4), (28, 11, 5.4), (39, 13, 4.2), (50, 13, 5.2)]):
        block(turn, 70 + i % 3 * 6, w, top, walls[i % 3], 3)
    for turn, w, top in ((-38, 24, 4.6), (-18, 20, 4.8), (12, 18, 6.4), (24, 20, 7.6), (45, 24, 7.4)):
        block(turn, 165, w, top, away, 0)
    mesh(points, faces, lit)
    # The Empire State Building
    a = math.radians(1.5)
    x, y = eye.x + math.sin(a) * 140, eye.y + math.cos(a) * 140
    for w, low, high in ((17, base, 3.0), (12.5, 3.0, 7.0), (8.6, 7.0, 20.0), (6.2, 20.0, 23.0), (4.0, 23.0, 25.5)):
        box((x, y, (low + high) / 2), (w, w * 0.8, high - low), away, sides="flr")
        box((x, y, high + 0.1), (w + 0.3, w * 0.8 + 0.3, 0.3), SNOW, sides="ft")
    lathe([(1.4, 25.5), (1.1, 28.0), (0.3, 30.0), (0.12, 31.0), (0, 36.0)], 8, away, move(x, y))


{"stage_tree": tree, "stage_deck": deck, "stage_skyline": skyline}[entry["name"]]()
