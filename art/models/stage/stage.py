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
STEEL = paint("steel", "#8f98a8", 0.6)
WOOD = paint("wood", "#9a6238", 0.15)
BLACK = paint("black", "#2b2836", 0.7)
LIGHTS = [paint(f"light{i}", color, 0.6, 0.95, "AB"[i % 2]) for i, color in enumerate(["#ff4a4a", "#ffd34a", "#4ade6e", "#58b4ff", "#ff7fd0", "#ffb03a"])]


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


def tube(path, radius, sides, material, at=Matrix()):
    path = [Vector(p) for p in path]
    points, faces = [], []
    side = (path[1] - path[0]).orthogonal().normalized()
    for i, p in enumerate(path):
        along = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        side = (side - along * side.dot(along)).normalized()
        other = along.cross(side)
        points += [p + (side * math.cos(TAU * k / sides) + other * math.sin(TAU * k / sides)) * radius for k in range(sides)]
    for i in range(len(path) - 1):
        for k in range(sides):
            a, b = i * sides + k, i * sides + (k + 1) % sides
            faces.append((a, b, b + sides, a + sides))
    mesh(points, faces, material, at)


def bulb(at, size, i):
    lathe([(0, -1.5), (0.62, -0.85), (0.75, -0.25), (0, 0.55)], 6, LIGHTS[i % len(LIGHTS)], Matrix.Translation(at) @ Matrix.Scale(size, 4))


def present(at, size, paper, ribbon):
    w, d, h = size
    box((0, 0, h * 0.42), (w, d, h * 0.84), paper, at, "blrf")
    box((0, 0, h * 0.88), (w * 1.08, d * 1.08, h * 0.24), paper, at)
    box((0, 0, h * 0.505), (w * 0.2, d * 1.12, h * 1.01), ribbon, at, "ftb")
    box((0, 0, h * 0.505), (w * 1.12, d * 0.2, h * 1.01), ribbon, at, "ltr")
    for side in (-1, 1):
        ball((side * w * 0.2, 0, h * 1.08), (w * 0.2, w * 0.09, w * 0.12), ribbon, 6, 4, at)


# Metres from the trunk to the middle of the track. Mirrored in src/world/stage.rs
RAILS = 2.0


def tree():
    leaves = [paint("leaf", "#1c9a55", 0.3), paint("leaf2", "#26b062", 0.3)]
    baubles = [RED, GOLD, paint("blue", "#3aa0ff", 0.95), paint("pink", "#ff6fae", 0.95), paint("silver", "#eef2ff", 0.95)]
    tiers, tips, spine = 7, 11, []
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
                ball((math.cos(angle) * far, math.sin(angle) * far, low - 0.08), 0.105 - 0.03 * u, baubles[(i * 2 + t) % 5], 7, 4)
        spine.append((wide, low, tall))
    # A string of lights wound up it, on the side that shows
    wound = 40
    for i in range(wound):
        u = i / (wound - 1)
        z = 0.55 + 3.35 * u
        angle = u * TAU * 5.5
        if math.sin(angle) > 0.5:
            continue
        reach = 0
        for wide, low, tall in spine:
            if low <= z <= low + tall:
                reach = max(reach, wide * (1 - (z - low) / tall * (1.15 if z - low < tall * 0.33 else 1)))
        bulb((math.cos(angle) * (reach + 0.05), math.sin(angle) * (reach + 0.05), z + 0.05), 0.062, i)
    top = 0.42 + 3.05 + 0.85
    star = paint("star", "#ffd84a", 0.8, 0.9)
    points = [(0, -0.13, 0), (0, 0.13, 0)]
    points += [(math.sin(TAU * i / 10) * (0.36 if i % 2 == 0 else 0.17), 0, math.cos(TAU * i / 10) * (0.36 if i % 2 == 0 else 0.17)) for i in range(10)]
    faces = [(0, 2 + (i + 1) % 10, 2 + i) for i in range(10)] + [(1, 2 + i, 2 + (i + 1) % 10) for i in range(10)]
    mesh(points, faces, star, move(z=top + 0.22))
    green, purple, sky = paint("paper", "#28b66a", 0.6), paint("paper2", "#8a5cf0", 0.6), paint("paper3", "#38a9f5", 0.6)
    present(move(-0.95, -0.95, 0, 0.35), (0.52, 0.52, 0.46), RED, GOLD)
    present(move(-0.3, -1.35, 0, -0.2), (0.62, 0.42, 0.3), green, WHITE)
    present(move(0.45, -1.2, 0, 0.5), (0.44, 0.44, 0.56), purple, GOLD)
    present(move(-0.32, -1.33, 0.32, 0.4), (0.34, 0.3, 0.26), sky, WHITE)
    present(move(1.1, -0.85, 0, -0.3), (0.5, 0.5, 0.4), WHITE, RED)
    # The toy train's track. The train itself is moved by src/world/stage.rs
    for r in (RAILS - 0.1, RAILS + 0.1):
        lathe([(r + 0.022, 0.05), (r + 0.022, 0.085), (r - 0.022, 0.085)], 32, STEEL)
    for i in range(32):
        box((RAILS, 0, 0.055), (0.32, 0.09, 0.03), WOOD, Matrix.Rotation(TAU * i / 32, 4, "Z"), "tfr")


def snowman(at):
    orange = paint("carrot", "#ff8a2a", 0.4)
    ball((0, 0, 0.3), (0.38, 0.38, 0.34), SNOW, 12, 7, at)
    ball((0, 0, 0.76), (0.28, 0.28, 0.26), SNOW, 12, 7, at)
    ball((0, 0, 1.12), (0.215, 0.215, 0.205), SNOW, 12, 7, at)
    lathe([(0.2, 0.93), (0.245, 0.96), (0.235, 1.02), (0.17, 1.03)], 12, RED, at)
    box((0.13, -0.25, 0.82), (0.1, 0.05, 0.26), RED, at @ Matrix.Rotation(0.1, 4, "Y"))
    lathe([(0, 1.26), (0.3, 1.255), (0.3, 1.29), (0.185, 1.295), (0.2, 1.58), (0, 1.58)], 14, BLACK, at)
    lathe([(0.192, 1.3), (0.2, 1.36), (0.18, 1.365)], 14, RED, at)
    lathe([(0.045, 0), (0, 0.24)], 6, orange, at @ Matrix.Translation((0, -0.2, 1.11)) @ Matrix.Rotation(math.pi / 2, 4, "X"))
    for x, z, y in ((-0.08, 1.18, -0.185), (0.08, 1.18, -0.185), (0, 0.84, -0.265), (0, 0.7, -0.275)):
        ball((x, y, z), 0.032, BLACK, 7, 5, at)
    tube([(math.sin(a) * 0.12, -0.2 + 0.03 * a * a, 1.085 - math.cos(a) * 0.075) for a in ((i / 6 - 0.5) * 2.4 for i in range(7))], 0.011, 4, BLACK, at)
    for side, lift in ((-1, 0.45), (1, 0.12)):
        tip = (side * 0.62, -0.06, 0.82 + lift)
        tube([(side * 0.22, -0.05, 0.8), tip], 0.02, 5, WOOD, at)
        tube([(side * 0.5, -0.06, 0.82 + lift * 0.7), (side * 0.62, -0.1, 0.85 + lift * 0.6)], 0.014, 4, WOOD, at)


def curve(knots, steps):
    knots = [Vector(k) for k in knots]
    out = []
    for i in range(1, len(knots) - 2):
        a, b, c, d = knots[i - 1:i + 3]
        for k in range(steps):
            t = k / steps
            out.append(((c - a) * t + (a * 2 - b * 5 + c * 4 - d) * t * t + (b * 3 - a - c * 3 + d) * t ** 3) * 0.5 + b)
    return out + [knots[-2]]


# The game's own slide on its way past: a red half pipe on grey steel, banked in its bend so that the water shows
def slide():
    water, light, foam = paint("water", "#2f9dff", 0.95, 0.15), paint("water2", "#7fd0ff", 0.95, 0.2), paint("foam", "#ffffff", 0.4, 0.15)
    path = curve([(17, 1, 5.2), (13, 6.5, 3.9), (8.5, 9.8, 2.65), (3.5, 11.3, 1.65), (-1.5, 11.4, 0.85), (-6.5, 10, 0.2), (-10.5, 6.8, -0.5), (-13, 2, -1.2), (-13.5, -4, -2)], 6)
    wide, arc = 1.25, 7
    inner, outer, wet = [], [], []
    for i, p in enumerate(path):
        along = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        level = along.cross(Vector((0, 0, 1))).normalized()
        bank = math.radians(34)
        out = level * math.cos(bank) + Vector((0, 0, 1)) * math.sin(bank)
        up = Vector((0, 0, 1)) * math.cos(bank) - level * math.sin(bank)
        point = lambda a, r: p + (out * math.sin(a) - up * math.cos(a)) * r + up * wide
        angles = [(k / (arc - 1) - 0.5) * 2.7 for k in range(arc)]
        inner += [point(a, wide) for a in angles]
        outer += [point(a, wide + 0.12) for a in angles]
        low, high, swirl = 0.05 * math.sin(i * 1.3), 0.05 * math.sin(i * 1.1 + 1), 0.12 * math.sin(i * 0.7)
        wet += [point(a, wide - lift) for a, lift in ((-0.62 + low, 0.02), (-0.52 + low * 1.5, 0.07), (0.02 + swirl, 0.09), (0.16 + swirl * 0.6, 0.09), (0.66 + high * 1.5, 0.07), (0.78 + high, 0.02))]

    def strip(points, across, material, low, high, flip=False):
        faces = [(i * across + k, i * across + k + 1, (i + 1) * across + k + 1, (i + 1) * across + k) for i in range(len(path) - 1) for k in range(low, high)]
        mesh(points, [f[::-1] for f in faces] if flip else faces, material)
    strip(inner, arc, RED, 0, arc - 1)
    strip(outer, arc, RED, 0, arc - 1, True)
    for k, material in enumerate((foam, water, light, water, foam)):
        strip(wet, 6, material, k, k + 1)
    for k, flip in ((0, True), (arc - 1, False)):
        strip([q for i in range(len(path)) for q in (inner[i * arc + k], outer[i * arc + k])], 2, WHITE, 0, 1, flip)
    for i in (8, 17, 25, 34):
        x, y, z = path[i]
        tube([(x, y, z + 0.1), (x, y, -14)], 0.14, 8, STEEL)
        lathe([(0.24, z - 0.5), (0.34, z - 0.12), (0.2, z)], 10, STEEL, move(x, y))


def deck():
    brick, dark = paint("brick", "#b5523f", 0.1), paint("brick2", "#8f3d33", 0.1)
    floor = -0.2
    lathe([(8.5, floor), (3.0, floor + 0.02), (1.6, floor + 0.05), (0, floor + 0.05)], 28, SNOW, move(0, -1))
    # The round stand
    lathe([(1.22, floor), (1.22, -0.03), (1.17, 0.0)], 32, RED)
    lathe([(1.17, 0.0), (0.9, 0.005)], 32, WHITE)
    lathe([(0.9, 0.005), (0.84, 0.006)], 32, GOLD)
    lathe([(0.84, 0.006), (0, 0.006)], 32, SNOW)
    for i in range(18):
        a = TAU * i / 18
        ball((math.cos(a) * 1.23, math.sin(a) * 1.23, -0.09), 0.05, LIGHTS[1] if i % 2 else LIGHTS[5], 6, 3)
    for x, y, r, h in ((-2.6, 1.2, 0.9, 0.24), (3.6, 0.2, 1.0, 0.26), (-4.2, 2.6, 1.3, 0.4), (5.6, 2.2, 1.1, 0.45), (0.0, 3.7, 1.0, 0.22), (-1.9, 3.6, 0.9, 0.34)):
        lathe([(1, 0), (0.86, 0.5), (0.5, 0.87), (0, 1)], 14, SNOW, Matrix.Translation((x, y, floor)) @ Matrix.Diagonal((r, r * 0.8, h, 1)))
    # The parapet round the roof, deep in snow
    wall = 4.6
    for i in range(11):
        a, b = (math.pi * (0.02 + 0.96 * k / 11) for k in (i, i + 1))
        p, q = (Vector((math.cos(t) * wall * 1.35, math.sin(t) * wall * 0.95, 0)) for t in (a, b))
        middle, along = (p + q) / 2, q - p
        at = Matrix.Translation(middle) @ Matrix.Rotation(math.atan2(along.y, along.x), 4, "Z")
        long = along.length + 0.12
        box((0, 0, 0.02), (long, 0.3, 0.6), brick if i % 2 else dark, at, "fblr")
        for row in range(3):
            for k in range(4):
                shade = dark if i % 2 else brick
                x = (k + (0.25 if row % 2 else 0.6)) / 4.4 * long - long / 2
                box((x, 0.151, -0.13 + row * 0.17), (0.2, 0.01, 0.07), shade, at, "b")
        lathe([(0.26, 0.0), (0.27, 0.08), (0.17, 0.2), (0, 0.23)], 8, SNOW, at @ Matrix.Translation((0, 0, 0.32)) @ Matrix.Diagonal((long * 1.95, 1, 1, 1)))
    # Strings of lights between poles
    poles = [(-6.3, 1.2, 3.1), (-3.3, 3.9, 3.0), (2.4, 4.0, 3.05), (6.1, 1.3, 3.2)]
    wire = paint("wire", "#2f4a3c", 0.3)
    for x, y, z in poles:
        for k in range(12):
            low, high = (floor + (z - floor) * j / 12 for j in (k, k + 1))
            lathe([(0.065, low), (0.065, high)], 8, RED if k % 2 else WHITE, move(x, y))
        ball((x, y, z), 0.1, GOLD, 8, 5)
        lathe([(0.24, floor + 0.05), (0.2, floor + 0.2), (0, floor + 0.28)], 10, SNOW, move(x, y))
    shift = 0
    for (a, b, count) in ((0, 1, 9), (1, 2, 13), (2, 3, 9)):
        a, b = Vector(poles[a]), Vector(poles[b])
        at = lambda t: a.lerp(b, t) - Vector((0, 0, 0.75 * 4 * t * (1 - t)))
        tube([at(i / 12) for i in range(13)], 0.014, 3, wire)
        for i in range(count):
            bulb(at((i + 0.5) / count) - Vector((0, 0, 0.09)), 0.095, i + shift)
        shift += count
    snowman(move(-1.36, 1.95, floor + 0.02, 0.28, 1.12))
    slide()


WINDOW = paint("window", "#ffd27a", 0.3, 0.8)
WINDOW2 = paint("window2", "#fff0c0", 0.3, 0.75)
PANE = paint("pane", "#46568f", 0.7)


# Lit windows on one wall, whose lower left corner is `at` and which runs `across` metres along it
def windows(origin, along, out, across, high, step, share, points, faces, dim):
    cols, rows = int(across / step[0]), int(high / step[1])
    if cols < 1 or rows < 1:
        return
    pad = (across - cols * step[0]) / 2
    for r in range(rows):
        for c in range(cols):
            roll = rng.random()
            if roll > share + 0.12:
                continue
            p = origin + along * (pad + (c + 0.24) * step[0]) + Vector((0, 0, (r + 0.28) * step[1])) + out * 0.06
            w, h = along * step[0] * 0.52, Vector((0, 0, step[1] * 0.56))
            kind = 2 if roll > share else 1 if roll < share * 0.25 else 0
            first = len(points[kind])
            points[kind] += [p, p + w, p + w + h, p + h]
            faces[kind].append((first, first + 1, first + 2, first + 3))


def skyline():
    kinds = [WINDOW, WINDOW2, PANE]
    points, faces = [[], [], []], [[], [], []]
    walls = [paint(f"wall{i}", c, 0.1) for i, c in enumerate(["#a8574a", "#c79a78", "#7f7bb0", "#b7786a", "#8d93c4", "#d3b497"])]
    base = -16.0
    eye = Vector((-0.5, -5, 1.2))

    def block(x, y, w, d, low, high, wall, step=(1.5, 1.9), share=0.4, cap=True):
        inner = "l" if x > eye.x else "r"
        box((x, y, (low + high) / 2), (w, d, high - low), wall, sides="f" + inner)
        box((x, y, high + 0.15), (w + 0.5, d + 0.5, 0.5), SNOW if cap else wall, sides="ft" + inner)
        bottom = max(low, -7.0)
        front = Vector((x - w / 2, y - d / 2, bottom))
        windows(front, Vector((1, 0, 0)), Vector((0, -1, 0)), w, high - bottom - 0.4, step, share, points, faces, 0)
        if inner == "l":
            windows(Vector((x - w / 2, y + d / 2, bottom)), Vector((0, -1, 0)), Vector((-1, 0, 0)), d, high - bottom - 0.4, step, share * 0.8, points, faces, 0)
        else:
            windows(Vector((x + w / 2, y - d / 2, bottom)), Vector((0, 1, 0)), Vector((1, 0, 0)), d, high - bottom - 0.4, step, share * 0.8, points, faces, 0)

    def tank(x, y, z, s):
        at = move(x, y, z, 0, s)
        for i in range(4):
            a = TAU * (i + 0.5) / 4
            tube([(math.cos(a) * 0.9, math.sin(a) * 0.9, 0), (math.cos(a) * 0.8, math.sin(a) * 0.8, 1.6)], 0.1, 4, BLACK, at)
        lathe([(1.15, 1.6), (1.1, 3.6)], 10, WOOD, at)
        lathe([(1.35, 3.6), (0, 4.6)], 10, SNOW, at)

    # Degrees right of straight ahead, metres away, width, depth, and the angle its top stands over the eye
    near = [(-47, 62, 12, 10, 3.5), (-38, 70, 11, 10, 5.4), (-29, 60, 10, 9, 3.0), (-21, 76, 10, 9, 6.0), (-13, 64, 9, 9, 4.0), (-6.5, 74, 7, 8, 5.6),
            (3.2, 66, 8, 9, 5.4), (10, 80, 9, 9, 8.0), (17, 62, 9, 9, 5.8), (24, 74, 9, 9, 9.2), (32, 64, 10, 9, 6.4), (40, 74, 12, 10, 8.4), (49, 64, 12, 10, 5.8)]
    for i, (turn, far, w, d, top) in enumerate(near):
        a = math.radians(turn)
        x, y, high = eye.x + math.sin(a) * far, eye.y + math.cos(a) * far, eye.z + math.tan(math.radians(top)) * far
        block(x, y, w, d, base, high, walls[(i * 5 + 1) % 6], share=0.38)
        if i % 3 == 0:
            tank(x - w * 0.15, y - d * 0.2, high + 0.3, 0.85)
        elif i % 3 == 1:
            block(x + w * 0.05, y, w * 0.55, d * 0.55, high, high + 2.6, walls[(i * 5 + 1) % 6], share=0.5)
    far = [(-52, 150, 26, 6.6), (-43, 170, 20, 8.6), (-34, 150, 20, 6.4), (-26, 175, 18, 9.0), (-17, 160, 18, 7.0), (-9.5, 180, 15, 9.2), (6.5, 165, 15, 10.2),
           (13.5, 185, 16, 12.4), (21, 160, 16, 10.0), (28.5, 180, 18, 12.6), (37, 165, 20, 10.2), (46, 175, 26, 11.4)]
    for i, (turn, away, w, top) in enumerate(far):
        a = math.radians(turn)
        x, y, high = eye.x + math.sin(a) * away, eye.y + math.cos(a) * away, eye.z + math.tan(math.radians(top)) * away
        wall = walls[2 if i % 2 else 4]
        block(x, y, w, w * 0.7, base, high - 5, wall, (2.6, 3.4), 0.3)
        block(x, y, w * 0.6, w * 0.45, high - 5, high, wall, (2.6, 3.4), 0.3)
    empire(eye, kinds, points, faces)
    a, away = math.radians(6.8), 150
    face = Matrix.Translation((eye.x + math.sin(a) * away, eye.y + math.cos(a) * away, eye.z + 41)) @ Matrix.Rotation(math.pi / 2, 4, "X")
    lathe([(9.5, 0), (0, 0)], 32, paint("moon", "#fff3c8", 0, 0.7), face)
    for x, y, r in ((3.6, 3.4, 2.0), (-4.2, 1.2, 1.4), (-1.0, -4.6, 2.3), (5.0, -3.0, 1.1), (-3.4, 5.6, 1.0)):
        lathe([(r, 0), (0, 0)], 14, paint("crater", "#f6e3b0", 0, 0.62), face @ Matrix.Translation((x, y, 0.3)))
    for kind, p, f in zip(kinds, points, faces):
        mesh(p, f, kind)


def empire(eye, kinds, points, faces):
    stone, strip = paint("stone", "#e2cdb4", 0.15), paint("strip", "#8c86a8", 0.4)
    a, away = math.radians(-1.8), 118
    x, y = eye.x + math.sin(a) * away, eye.y + math.cos(a) * away
    foot = -12.0

    def tier(w, d, low, high, strips, share):
        box((x, y, (low + high) / 2), (w, d, high - low), stone, sides="flr")
        box((x, y, high + 0.1), (w + 0.35, d + 0.35, 0.3), SNOW, sides="flrt")
        for i in range(strips):
            c = x - w / 2 + (i + 0.5) / strips * w
            half = w / strips * 0.24
            tall = high - low - 0.8
            mesh([(c - half, y - d / 2 - 0.04, low), (c + half, y - d / 2 - 0.04, low), (c + half, y - d / 2 - 0.04, low + tall), (c - half, y - d / 2 - 0.04, low + tall)], [(0, 1, 2, 3)], strip)
            rows = int(tall / 1.05)
            for r in range(rows):
                if rng.random() < share:
                    kind = 0 if rng.random() < 0.7 else 1
                    z = low + (r + 0.25) * tall / rows
                    first = len(points[kind])
                    points[kind] += [Vector((c - half, y - d / 2 - 0.09, z)), Vector((c + half, y - d / 2 - 0.09, z)), Vector((c + half, y - d / 2 - 0.09, z + 0.6)), Vector((c - half, y - d / 2 - 0.09, z + 0.6))]
                    faces[kind].append((first, first + 1, first + 2, first + 3))

    tier(16, 12, foot, 1.5, 9, 0.6)
    tier(12.5, 10, 1.5, 5.0, 8, 0.6)
    tier(8.6, 8, 5.0, 19.0, 6, 0.62)
    tier(6.6, 6.4, 19.0, 21.2, 5, 0.8)
    green, red, cream = paint("crown", "#35e07a", 0.3, 0.95), paint("crown2", "#ff4d4d", 0.3, 0.95), paint("crown3", "#fff3d6", 0.3, 0.9)
    box((x, y, 22.2), (5.4, 5.2, 2.0), green, sides="flrt")
    box((x, y, 23.7), (4.2, 4.0, 1.4), red, sides="flrt")
    lathe([(1.45, 24.4), (1.35, 26.6), (1.0, 27.4), (0.55, 28.2)], 8, green, move(x, y))
    lathe([(1.6, 25.2), (1.6, 25.7)], 8, cream, move(x, y))
    lathe([(0.5, 28.2), (0.32, 29.6), (0.14, 31.0), (0.1, 34.5), (0, 34.6)], 6, red, move(x, y))


{"stage_tree": tree, "stage_deck": deck, "stage_skyline": skyline}[entry["name"]]()
