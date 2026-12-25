# What the stacks are made of. `entry["name"]` says which
import random

exec(open("art/models/props/kit.py", encoding="utf-8").read())

WHITE, INK, STEEL = "#ffffff", "#25222e", "#b9c2cc"
A = paint(WHITE, "A", 0.7)
B = paint(WHITE, "B", 0.7)
GOLD = paint("#ffc62e", gloss=0.9, glow=0.1)


def fetch(file, turn=0):
    bpy.ops.import_scene.gltf(filepath=os.path.abspath("art/models/props/" + file))
    bpy.context.view_layer.update()
    meshes = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    for o in meshes:
        at = Matrix.Rotation(math.radians(turn), 4, "Z") @ o.matrix_world
        o.parent = None
        o.matrix_world = at
    return meshes


# Paints every face by what `choose` says of its middle, the way it faces and the colour it came with
def dress(meshes, choose):
    for o in meshes:
        o.data = o.data.copy()
        uvs, seen = o.data.uv_layers.active, {}
        came = []
        for f in o.data.polygons:
            uv = None
            if uvs:
                corners = [uvs.data[i].uv for i in f.loop_indices]
                uv = [sum(c[k] for c in corners) / len(corners) for k in (0, 1)]
            came.append(shade(o.material_slots[f.material_index].material, uv, seen))
        o.data.materials.clear()
        slots = []
        for f, color in zip(o.data.polygons, came):
            p = choose(o.matrix_world @ f.center, (o.matrix_world.to_3x3() @ f.normal).normalized(), color)
            if p not in slots:
                slots.append(p)
                o.data.materials.append(p)
            f.material_index = slots.index(p)
    bpy.context.view_layer.update()


def crate():
    wood, dark = [paint(c, gloss=0.25) for c in ("#f0ab52", "#e2953c", "#f7bd6c")], paint("#a8642a", gloss=0.2)
    box((0.86, 0.86, 0.86), dark, bevel=0)
    for i in range(3):
        at = place((0, 0, (i - 1) * 0.29))
        box((0.92, 0.92, 0.265), wood[i], at, 0.03)
    for x in (-1, 1):
        for y in (-1, 1):
            box((0.17, 0.17, 1.0), A, place((x * 0.42, y * 0.42, 0)), 0.035)
    for turn in (0, 90, 180, 270):
        spin = place(turn=(0, 0, turn))
        box((0.7, 0.06, 0.15), A, spin @ place((0, -0.475, 0.42)), 0.02)
        box((0.7, 0.06, 0.15), A, spin @ place((0, -0.475, -0.42)), 0.02)


def ball_():
    panels = [A, paint(WHITE, gloss=0.8), B, paint(WHITE, gloss=0.8), paint("#ffcf24", gloss=0.8), paint(WHITE, gloss=0.8)]
    o = ball(0.5, panels[0], sides=18, rings=8)
    for p in panels[1:]:
        o.data.materials.append(p)
    for f in o.data.polygons:
        f.material_index = int((math.atan2(f.center.y, f.center.x) / math.tau + 0.5) * 6) % 6
    for z, turn in ((0.485, 0), (-0.485, 180)):
        lathe([(0.13, 0), (0.09, 0.02), (0, 0.025)], A, place((0, 0, z), (turn, 0, 0)), 10)


def duck():
    yellow, beak, ink = A, paint("#ff8a1c", gloss=0.6), paint(INK, gloss=0.9)
    dress(fetch("duck.glb"), lambda at, out, c: yellow if c[1] > 150 else beak if c[0] > 120 else ink)


def swim():
    ring(0.46, 0.185, [A, A, B, B], steps=20, sides=8)


def pin():
    white, band = paint(WHITE, gloss=0.9), paint(WHITE, "A", 0.9)
    lathe([(0.12, -0.6), (0.155, -0.57), (0.19, -0.42), (0.225, -0.22), (0.21, -0.02), (0.15, 0.16), (0.118, 0.22), (0.1, 0.27), (0.1, 0.32), (0.135, 0.43), (0.135, 0.5), (0.1, 0.57), (0, 0.61)],
          [white] * 5 + [band, white, band] + [white] * 4, sides=12)


STAVES = ["#f0ab52", "#e2953c", "#f7bd6c"]


def barrel():
    sides = 12
    wood = [paint(c, gloss=0.3) for c in STAVES]
    o = lathe([(0.35, -0.53), (0.42, -0.27), (0.445, 0), (0.42, 0.27), (0.35, 0.53)], wood[0], sides=sides)
    for p in wood[1:]:
        o.data.materials.append(p)
    dark = paint("#a8642a", gloss=0.2)
    o.data.materials.append(dark)
    for f in o.data.polygons:
        f.material_index = 3 if abs(f.normal.z) > 0.9 else int((math.atan2(f.center.x, -f.center.y) / math.tau + 1) * sides) % 3
    for z in (0.53, -0.53):
        lathe([(0.35, 0), (0.33, 0.03 * (1 if z > 0 else -1)), (0.29, 0.03 * (1 if z > 0 else -1)), (0.28, 0)], wood[1], place((0, 0, z)), sides)
    for z, r in ((0.3, 0.425), (-0.3, 0.425)):
        lathe([(r - 0.05, -0.055), (r + 0.012, -0.045), (r + 0.012, 0.045), (r - 0.05, 0.055)], A, place((0, 0, z)), sides)


def balloon():
    skin = paint(WHITE, "A", 1.0, 0.12)
    lathe([(0.03, -0.5), (0.11, -0.44), (0.24, -0.28), (0.36, -0.06), (0.41, 0.13), (0.37, 0.32), (0.22, 0.47), (0, 0.52)], skin, sides=14)
    lathe([(0.085, -0.58), (0.03, -0.49)], skin, sides=8)
    points = [(math.sin(i * 1.25) * 0.05, 0, -0.55 - i * 0.2) for i in range(6)]
    tube(points, 0.013, paint(WHITE, glow=0.2), sides=3)


def bow(z, size=1.0, slot=B):
    for way in (-1, 1):
        loop = [(way * (0.02 + 0.3 * math.sin(t * math.pi)) * size, 0, (0.02 + 0.2 * math.sin(t * math.tau * 0.92 + 0.2)) * size) for t in [i / 7 for i in range(8)]]
        tube(loop, 0.06 * size, slot, place((0, 0, z + 0.09 * size), (0, way * -14, 0)), 4, False, 0.5)
        box((0.3 * size, 0.1 * size, 0.03), slot, place((way * 0.16 * size, -0.06, z + 0.02), (0, way * 14, way * -28)), 0.01)
    ball(0.09 * size, slot, place((0, 0, z + 0.07 * size)), 7, 4)


def present():
    box((0.86, 0.86, 0.72), A, place((0, 0, -0.09)), 0.035)
    lid(0.33)
    box((0.2, 0.885, 0.73), B, place((0, 0, -0.09)), 0.02)
    box((0.885, 0.2, 0.73), B, place((0, 0, -0.09)), 0.02)


def lid(z=0.0):
    box((0.96, 0.96, 0.2), A, place((0, 0, z)), 0.035)
    box((0.21, 0.985, 0.225), B, place((0, 0, z)), 0.02)
    box((0.985, 0.21, 0.225), B, place((0, 0, z)), 0.02)
    bow(z + 0.1)


def cone():
    orange, white = paint("#ff6a14", gloss=0.6), paint(WHITE, gloss=0.6, glow=0.1)
    dress(fetch("cone.glb"), lambda at, out, c: white if c[2] > 120 else orange)


def taxi():
    yellow, black, white = paint("#ffc20e", gloss=0.75), paint(INK, gloss=0.6), paint(WHITE, gloss=0.6)
    lathe([(0.38, -0.53), (0.42, -0.49), (0.42, -0.34), (0.45, -0.31), (0.45, -0.25), (0.42, -0.22), (0.42, 0.22), (0.45, 0.25), (0.45, 0.31), (0.42, 0.34), (0.42, 0.49), (0.38, 0.53), (0.35, 0.53), (0.33, 0.47), (0, 0.47)], yellow, sides=16)
    for row in (0, 1):
        o = lathe([(0.425, row * 0.13 - 0.13), (0.43, row * 0.13)], black, sides=16)
        o.data.materials.append(white)
        for f in list(o.data.polygons):
            f.material_index = (int((math.atan2(f.center.x, -f.center.y) / math.tau + 1) * 16) + row) % 2


# Two boxes askew on each other, the way they are carried out
def pizza():
    card, red, green = paint("#fff6e6", gloss=0.35), paint("#e8322b", gloss=0.4), paint("#1f9d4d", gloss=0.4)
    crust, cheese = paint("#e6a348", gloss=0.3), paint("#ffd257", gloss=0.5)
    for turn, x, z in ((4, 0.0, -0.235), (-5, 0.03, 0.225)):
        at = place((x, 0, z), (0, 0, turn))
        box((1.08, 1.08, 0.45), card, at, 0.035)
        for low, band in ((0.13, red), (-0.18, green)):
            slab([(-0.546, low), (0.546, low), (0.546, low + 0.05), (-0.546, low + 0.05)], 1.092, band, at, 0)
        words("PIZZA", 0.2, 0, red, at @ place((0, -0.543, 0.005)), detail=1)
    top = place((-0.02, 0, 0.46), (0, 0, 3))
    lathe([(0.42, 0), (0.39, 0.035), (0.34, 0.03)], crust, top, 14)
    lathe([(0.345, 0.015), (0, 0.025)], cheese, top, 14)
    for x, y in ((0.02, -0.19), (0.19, 0.03), (-0.17, -0.02), (0.03, 0.18)):
        lathe([(0.07, 0.02), (0, 0.035)], red, top @ place((x, y, 0)), 6)


def slice_():
    red, crust, cheese = paint("#e8322b", gloss=0.5), paint("#d98f38", gloss=0.3), paint("#ffcf4d", gloss=0.6)
    slab([(0, -0.34), (0.2, 0.22), (-0.2, 0.22)], 0.07, cheese, place(turn=(90, 0, 0)), 0)
    tube([(-0.22, 0.24, 0.01), (-0.08, 0.28, 0.02), (0.08, 0.28, 0.02), (0.22, 0.24, 0.01)], 0.065, crust, sides=6)
    for x, y in ((-0.07, 0.12), (0.08, 0.05), (0, -0.12)):
        lathe([(0.055, 0), (0.04, 0.02), (0, 0.022)], red, place((x, y, 0.035)), 6)


def pretzel():
    crust, salt = paint("#cf7022", gloss=0.7), paint(WHITE, gloss=0.5)
    parts = fetch("pretzel.glb")
    # Its grains of salt are finer than a pixel, so only a few big ones go back on
    for o in [o for o in parts if o.name.startswith("salt")]:
        parts.remove(o)
        bpy.data.objects.remove(o)
    dress(parts, lambda at, out, c: crust)
    spots = [(o.matrix_world @ f.center, (o.matrix_world.to_3x3() @ f.normal).normalized()) for o in parts for f in o.data.polygons]
    low, high = min(p.y for p, n in spots), max(p.z for p, n in spots)
    facing = [(p, n) for p, n in spots if n.y < -0.75]
    random.seed(5)
    size = 0.02 * (high - min(p.z for p, n in spots))
    for p, n in random.sample(facing, 16):
        box((size * 1.5, size * 1.5, size), salt, Matrix.LocRotScale(p, n.to_track_quat("Z", "Y"), None), 0)


def bagel():
    crust, crumb, cream = paint("#d98a3a", gloss=0.6), paint("#f6cd8c", gloss=0.2), paint("#fffaf0", gloss=0.5)
    green, seed = paint("#5cc04a", gloss=0.4), paint("#fff0cf", gloss=0.3)
    points = lambda r: [(r * math.sin(i / 16 * math.tau), -r * math.cos(i / 16 * math.tau), 0) for i in range(16)]
    for r, z, paints in ((0.2, -0.05, crust), (0.205, 0.05, crust)):
        half = [(0.32 + r * math.cos(a), z + 0.75 * r * math.sin(a) * (1 if z > 0 else -1)) for a in (k / 5 * math.pi for k in range(6))]
        lathe(half if z > 0 else half, paints, sides=16)
    lathe([(0.5, -0.05), (0.545, 0.0), (0.5, 0.05)], cream, sides=16)
    lathe([(0.14, -0.05), (0.11, 0.0), (0.14, 0.05)], cream, sides=16)
    random.seed(4)
    for i in range(12):
        a, r = i / 12 * math.tau + random.random() * 0.3, 0.32 + random.uniform(-0.09, 0.09)
        z = 0.05 + 0.75 * math.sqrt(max(0.205 ** 2 - (r - 0.32) ** 2, 0))
        box((0.055, 0.03, 0.025), seed, place((r * math.sin(a), -r * math.cos(a), z), (0, 0, random.random() * 180)), 0)


def hotdog():
    bun, meat, mustard = paint("#f0b057", gloss=0.4), paint("#d8432b", gloss=0.7), paint("#ffd21f", gloss=0.7)
    for side in (-1, 1):
        ball((0.6, 0.19, 0.2), bun, place((0, side * 0.13, -0.05), (side * 14, 0, 0)), 10, 7)
    tube([(-0.62, 0, 0.09), (-0.4, 0, 0.07), (0, 0, 0.06), (0.4, 0, 0.07), (0.62, 0, 0.09)], lambda t: 0.135, meat, sides=8)
    for x in (-0.62, 0.62):
        ball(0.133, meat, place((x, 0, 0.09)), 8, 4)
    wave = [(-0.5 + i / 10, 0.06 * (1 if i % 2 else -1), 0.2) for i in range(11)]
    tube(wave, 0.03, mustard, sides=4)


def cart():
    yellow, red, steel, ink, white = paint("#ffc91f", gloss=0.7), paint("#f0322d", gloss=0.6), paint(STEEL, gloss=0.8), paint(INK, gloss=0.5), paint(WHITE, gloss=0.5)
    box((1.5, 0.85, 0.72), yellow, place((0, 0, 0.62)), 0.05)
    box((1.6, 0.95, 0.09), steel, place((0, 0, 1.02)), 0.03)
    box((1.52, 0.03, 0.16), red, place((0, -0.425, 0.86)), 0)
    for x in (-0.48, 0.52):
        for y in (-0.44, 0.44):
            lathe([(0.27, -0.06), (0.3, -0.03), (0.3, 0.03), (0.26, 0.06), (0.14, 0.06), (0.1, 0.09), (0, 0.09)], [ink] * 4 + [steel] * 2, place((x, y, 0.3), (90 if y < 0 else -90, 0, 0)), 10)
    tube([(-0.78, -0.3, 0.9), (-1.0, -0.3, 0.98), (-1.0, 0.3, 0.98), (-0.78, 0.3, 0.9)], 0.035, steel, sides=5)
    words("HOT DOGS", 0.33, 0, red, place((0, -0.435, 0.6)), detail=1)
    tube([(0, 0.1, 1.0), (0, 0.1, 2.25)], 0.04, steel, sides=6)
    o = lathe([(1.05, 1.95), (0.98, 2.08), (0.6, 2.3), (0, 2.45)], red, place((0, 0.1, 0)), 12)
    o.data.materials.append(yellow)
    for f in o.data.polygons:
        f.material_index = int((math.atan2(f.center.x, -f.center.y) / math.tau + 1) * 12) % 2
    ball(0.07, GOLD, place((0, 0.1, 2.48)), 6, 4)
    for x in (0.35, 0.58):
        ball((0.17, 0.08, 0.08), paint("#f0b057"), place((x, -0.12, 1.12)), 8, 5)
        ball((0.2, 0.045, 0.05), paint("#d8432b", gloss=0.7), place((x, -0.12, 1.17)), 7, 4)
    # It rolls about the middle of its box
    for o in bpy.context.scene.objects:
        o.matrix_world = place((0, 0, -0.75)) @ o.matrix_world


def parasol():
    o = lathe([(1.05, -0.2), (0.98, -0.07), (0.6, 0.15), (0, 0.3)], paint("#f0322d", gloss=0.6), sides=12)
    o.data.materials.append(paint("#ffc91f", gloss=0.7))
    for f in o.data.polygons:
        f.material_index = int((math.atan2(f.center.x, -f.center.y) / math.tau + 1) * 12) % 2
    tube([(0, 0, -0.9), (0, 0, 0.2)], 0.04, paint(STEEL, gloss=0.8), sides=6)


def sign():
    green, white, steel = paint("#0f7a45", gloss=0.5), paint(WHITE, gloss=0.4, glow=0.15), paint(STEEL, gloss=0.7)
    lathe([(0.24, -0.9), (0.2, -0.82), (0.055, -0.78), (0.055, 0.9)], steel, sides=8)
    ball(0.085, steel, place((0, 0, 0.93)), 8, 5)
    for text, z, turn in (("5 AV", 0.66, 6), ("B'WAY", 0.3, -8)):
        spin = place((0, 0, z), (0, 0, turn))
        box((1.36, 0.06, 0.32), white, spin, 0.02)
        box((1.3, 0.075, 0.26), green, spin, 0.015)
        words(text, 0.27, 0, white, spin @ place((0, -0.041, 0.0)), detail=1)


def hydrant():
    red, silver, dark = paint("#f02a2e", gloss=0.75), paint("#ffd23a", gloss=0.8), paint("#a81420", gloss=0.5)
    parts = fetch("hydrant.glb")
    low = min((o.matrix_world @ v.co).z for o in parts for v in o.data.vertices)
    high = max((o.matrix_world @ v.co).z for o in parts for v in o.data.vertices)
    wide = max(abs((o.matrix_world @ v.co).x) for o in parts for v in o.data.vertices)

    def choose(at, out, c):
        up = (at.z - low) / (high - low)
        if up > 0.78 or up > 0.4 and abs(at.x) > wide * 0.6:
            return silver
        return dark if up < 0.08 else red
    dress(parts, choose)


def bauble():
    skin, band = paint(WHITE, "A", 1.0, 0.08), paint(WHITE, "B", 0.9, 0.12)
    lathe([(0, -0.5), (0.2, -0.455), (0.37, -0.33), (0.47, -0.15), (0.495, -0.08), (0.495, 0.08), (0.47, 0.15), (0.37, 0.33), (0.2, 0.455), (0.12, 0.48)],
          [skin] * 4 + [band] + [skin] * 4, sides=16)
    lathe([(0.13, 0.47), (0.13, 0.57), (0.11, 0.59), (0, 0.6)], GOLD, sides=10)
    ring(0.07, 0.022, GOLD, place((0, 0, 0.65), (90, 0, 0)), 7, 3)
    for i in range(6):
        a = (i + 0.5) / 6 * math.tau
        lathe([(0.06, 0), (0, 0.035)], band, place((0.425 * math.sin(a), -0.425 * math.cos(a), 0.25), (62, 0, math.degrees(a))), 5)


# Stouter than life, to show from down the slide
def cane():
    red, white = paint("#f3202f", gloss=0.85), paint(WHITE, gloss=0.85)
    dress(fetch("cane.glb"), lambda at, out, c: red if c[1] < 120 else white)
    for o in bpy.context.scene.objects:
        for v in o.data.vertices:
            v.co += v.normal * 0.018 * max(o.dimensions) / max(o.scale)


def snowman():
    snow, coal, carrot = paint("#ffffff", gloss=0.25, glow=0.08), paint(INK, gloss=0.6), paint("#ff8420", gloss=0.5)
    scarf, bark = paint(WHITE, "A", 0.3), paint("#7a4a28", gloss=0.1)
    ball((0.42, 0.42, 0.37), snow, place((0, 0, 0.33)), 12, 7)
    ball((0.32, 0.32, 0.29), snow, place((0, 0, 0.79)), 11, 6)
    ball((0.24, 0.24, 0.23), snow, place((0, 0, 1.18)), 11, 6)
    ring(0.21, 0.065, scarf, place((0, 0, 1.0)), 11, 5)
    box((0.13, 0.05, 0.3), scarf, place((0.15, -0.28, 0.86), (12, 0, 8)), 0.02)
    lathe([(0.06, 0), (0.0, 0.26)], carrot, place((0, -0.2, 1.17), (96, 0, 0)), 7)
    for x in (-0.09, 0.09):
        ball(0.037, coal, place((x, -0.205, 1.25)), 5, 3)
    for z in (0.7, 0.82, 0.94):
        ball(0.035, coal, place((0, -0.32 + abs(z - 0.79) * 0.3, z)), 5, 3)
    lathe([(0.27, 1.36), (0.27, 1.39), (0.17, 1.4), (0.18, 1.64), (0.17, 1.66), (0, 1.66)], coal, sides=11)
    lathe([(0.176, 1.4), (0.182, 1.47)], scarf, sides=11)
    for way in (-1, 1):
        tube([(way * 0.27, 0, 0.85), (way * 0.48, 0, 1.0), (way * 0.62, 0, 1.12)], 0.025, bark, sides=4)
        tube([(way * 0.5, 0, 1.01), (way * 0.6, 0, 0.99)], 0.018, bark, sides=3)


def ginger():
    dough, icing, red, green = paint("#b5672e", gloss=0.35), paint(WHITE, gloss=0.6), paint("#f0322d", gloss=0.7), paint("#22b14c", gloss=0.6)
    parts = fetch("ginger.glb")

    def choose(at, out, c):
        return icing if min(c) > 200 else green if c[1] > c[0] else red if c[1] < 60 else dough
    dress(parts, choose)
    for o in parts:
        o.matrix_world = Matrix.Rotation(math.radians(90), 4, "X") @ o.matrix_world


def icecream():
    cone, line, cream = paint("#eda851", gloss=0.3), paint("#cf8232", gloss=0.2), paint(WHITE, "A", 0.55)
    sprinkles = [paint(c, gloss=0.6) for c in ("#ffd21f", "#2492ff", "#ffffff", "#f0322d")]
    lathe([(0.03, -0.62), (0.13, -0.36), (0.26, -0.02), (0.29, 0.02), (0.29, 0.08)], [cone, cone, cone, line], sides=12)
    for z, r in ((-0.36, 0.135), (-0.18, 0.205)):
        lathe([(r, -0.02), (r + 0.022, 0), (r + 0.012, 0.025)], line, place((0, 0, z)), 12)
    for i in range(8):
        a = i / 8 * math.tau
        ball((0.12, 0.12, 0.09), cream, place((0.24 * math.sin(a), -0.24 * math.cos(a), 0.1)), 6, 4)
    lathe([(0.3, 0.1), (0.33, 0.22), (0.3, 0.37), (0.2, 0.5), (0.08, 0.57), (0, 0.6)], cream, sides=12)
    random.seed(2)
    for i in range(10):
        a, up = i * 2.4, random.uniform(0.15, 1.2)
        n = Vector((math.sin(a) * math.cos(up), -math.cos(a) * math.cos(up), math.sin(up)))
        box((0.08, 0.025, 0.025), sprinkles[i % 4], Matrix.LocRotScale(Vector((0, 0, 0.24)) + n * 0.335, n.to_track_quat("Z", "Y") @ Euler((0, 0, i)).to_quaternion(), None), 0)
    ball(0.075, paint("#e8142f", gloss=0.9), place((0, 0, 0.64)), 7, 4)


def kernel():
    corn, butter = paint("#fff6d8", gloss=0.3, glow=0.05), paint("#ffd873", gloss=0.4)
    for i, (x, y, z) in enumerate(((0, 0, 0.05), (0.09, 0, -0.02), (-0.07, 0.07, -0.02), (-0.05, -0.08, 0.0))):
        ball(0.1, butter if i == 3 else corn, place((x, y, z)), 5, 3)


def popcorn():
    red, white = paint("#ee2b33", gloss=0.5), paint(WHITE, gloss=0.5)
    corn, butter = paint("#fff6d8", gloss=0.3, glow=0.05), paint("#ffdb80", gloss=0.4)
    low, high, tall, count = 0.33, 0.45, 0.74, 5
    bm = bmesh.new()
    for turn in range(4):
        spin = Matrix.Rotation(turn * math.pi / 2, 4, "Z")
        for i in range(count):
            u, v = i / count * 2 - 1, (i + 1) / count * 2 - 1
            lip = 0.05 * (1 if i % 2 == 0 else 0.4)
            f = bm.faces.new([bm.verts.new(spin @ Vector(p)) for p in ((u * low, -low, -0.5), (v * low, -low, -0.5), (v * high, -high, -0.5 + tall + lip), (u * high, -high, -0.5 + tall + lip))])
            f.material_index = i % 2
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
    mesh = bpy.data.meshes.new("box")
    bm.to_mesh(mesh)
    put(mesh, [red, white], Matrix())
    box((low * 2, low * 2, 0.02), red, place((0, 0, -0.49)), 0)
    lathe([(0.2, 0), (0.16, 0.01), (0, 0.012)], paint("#ffd21f", gloss=0.5), place((0, -0.4, -0.13), (98, 0, 0)), 12)
    random.seed(7)
    spots = [(x * 0.24, y * 0.24, 0.24) for x in (-1, 0, 1) for y in (-1, 0, 1)] + [(0.12, -0.12, 0.38), (-0.12, 0.1, 0.38), (0.1, 0.14, 0.36), (-0.14, -0.13, 0.36), (0, 0, 0.45)]
    for i, (x, y, z) in enumerate(spots):
        r = random.uniform(0.13, 0.17)
        ball((r, r, r * 0.9), butter if i % 4 == 1 else corn, place((x + random.uniform(-0.03, 0.03), y, z + random.uniform(-0.02, 0.05)), (random.random() * 90, 0, random.random() * 90)), 5, 3)


def spotlight():
    black, steel, lamp = paint("#38364a", gloss=0.6), paint(STEEL, gloss=0.8), paint("#fff3b0", gloss=0.6, glow=1.0)
    lathe([(0.3, 0), (0.3, 0.05), (0.08, 0.1), (0.05, 0.12), (0.05, 0.42)], steel, sides=12)
    for x in (-1, 1):
        tube([(0, 0, 0.42), (x * 0.3, 0, 0.44), (x * 0.34, 0, 0.74)], 0.03, steel, sides=5)
    tilt = place((0, 0, 0.74), (76, 0, 0))
    lathe([(0.17, -0.34), (0.24, -0.27), (0.25, 0.12), (0.31, 0.17), (0.31, 0.3), (0.27, 0.3), (0.26, 0.24), (0, 0.27)], [black] * 5 + [lamp] * 2, tilt, 12)
    for i, turn in enumerate((0, 90, 180, 270)):
        flap = tilt @ place(turn=(0, 0, turn))
        slab([(-0.18, 0), (0.18, 0), (0.26, 0.2), (-0.26, 0.2)], 0.02, black, flap @ place((0, -0.3, 0.3), (28, 0, 0)), 0)


def drum():
    shell, rim, skin = paint(WHITE, "A", 0.8), GOLD, paint("#fff8e8", gloss=0.4)
    lathe([(0.0, -0.4), (0.46, -0.4), (0.46, 0.4), (0.0, 0.405)], [skin, shell, skin], sides=16)
    for z in (-0.36, 0.36):
        lathe([(0.45, -0.07), (0.5, -0.06), (0.5, 0.06), (0.45, 0.07)], rim, place((0, 0, z)), 16)
    rope = [(0.475 * math.sin(i / 16 * math.tau), -0.475 * math.cos(i / 16 * math.tau), 0.27 * (1 if i % 2 else -1)) for i in range(16)]
    tube(rope, 0.022, paint(WHITE, gloss=0.4), sides=4, closed=True)


def hat():
    felt, band = paint("#2c2740", gloss=0.65), paint(WHITE, "A", 0.7)
    lathe([(0.3, -0.36), (0.5, -0.36), (0.54, -0.31), (0.52, -0.28), (0.34, -0.29), (0.32, -0.26), (0.315, 0.0), (0.35, 0.33), (0.33, 0.37), (0, 0.38)], felt, sides=18)
    lathe([(0.336, -0.28), (0.33, -0.08)], band, sides=18)


def letter():
    frame, face, bulb = paint(WHITE, "A", 0.7), paint("#fff8dc", gloss=0.4, glow=0.55), paint("#ffe58a", gloss=0.6, glow=1.0)
    which = entry["letter"]
    box((0.98, 0.5, 0.98), frame, bevel=0.05)
    box((0.84, 0.52, 0.84), paint("#2b2540", gloss=0.5), bevel=0)
    words(which, 0.92, 0.1, face, place((0, -0.29, 0.0)), detail=1)
    for i in range(4):
        for k in range(4):
            at = Vector((-0.455 + 0.3033 * k, -0.265, 0.455))
            ball(0.05, bulb, Matrix.Rotation(i * math.pi / 2, 4, "Y") @ Matrix.Translation(at), 4, 2)


def pumpkin():
    skin, stem, leaf = paint("#ff8a1e", gloss=0.5), paint("#5c8a35", gloss=0.2), paint("#4bab3c", gloss=0.3)
    lathe([(0.06, -0.33), (0.28, -0.36), (0.46, -0.22), (0.53, 0.0), (0.48, 0.2), (0.3, 0.34), (0.12, 0.31), (0.05, 0.27)], skin, sides=24, lobes=(8, 0.2))
    tube([(0, 0, 0.24), (0.01, 0, 0.4), (0.08, 0, 0.52)], lambda t: 0.075 - 0.025 * t, stem, sides=6)
    slab([(0, 0), (0.12, 0.1), (0.16, 0.24), (0, 0.32), (-0.14, 0.22), (-0.1, 0.1)], 0.02, leaf, place((-0.04, -0.03, 0.33), (74, 0, -40)), 0)


AUTUMN = ["#ff8a1f", "#f0462c", "#ffc423", "#d9611f", "#ffa636"]


def leafshape(size):
    return [(0, -0.5 * size), (0.32 * size, -0.2 * size), (0.42 * size, 0.1 * size), (0.18 * size, 0.18 * size), (0, 0.55 * size), (-0.18 * size, 0.18 * size), (-0.42 * size, 0.1 * size), (-0.32 * size, -0.2 * size)]


def leaves():
    random.seed(3)
    ball((0.6, 0.6, 0.42), paint(AUTUMN[3], gloss=0.15), place((0, 0, 0.02)), 9, 5)
    # Only the outer side of each is ever seen
    for i in range(44):
        a, up = i * 2.4, math.asin((i + 0.5) / 44)
        n = Vector((math.sin(a) * math.cos(up), -math.cos(a) * math.cos(up), math.sin(up)))
        turn = (n + Vector((random.uniform(-0.45, 0.45), random.uniform(-0.45, 0.45), 0.2))).to_track_quat("-Y", "Z") @ Euler((0, random.random() * 6, 0)).to_quaternion()
        at = Matrix.LocRotScale(Vector((n.x * 0.63, n.y * 0.63, 0.02 + n.z * 0.45)), turn, None)
        bm = bmesh.new()
        shape = bm.faces.new([bm.verts.new((x, 0, z)) for x, z in leafshape(random.uniform(0.36, 0.46))])
        if shape.normal.y > 0:
            shape.normal_flip()
        mesh = bpy.data.meshes.new("leaf")
        bm.to_mesh(mesh)
        put(mesh, [paint(AUTUMN[i % 5], gloss=0.25)], at)


def leaf():
    slab(leafshape(0.42), 0.035, A, bevel=0)


def basket():
    wicker, dark, cloth, white = paint("#dca055", gloss=0.2), paint("#b97836", gloss=0.2), paint("#ee2f3a", gloss=0.3), paint(WHITE, gloss=0.3)
    box((1.0, 0.72, 0.46), wicker, place((0, 0, -0.17)), 0.05, taper=1.12)
    for z in (-0.3, -0.14):
        box((1.06 + (z + 0.4) * 0.2, 0.78 + (z + 0.4) * 0.2, 0.045), dark, place((0, 0, z)), 0.015)
    box((1.18, 0.88, 0.07), dark, place((0, 0, 0.07)), 0.025)
    cover = bmesh.new()
    for i in range(6):
        for k in range(4):
            f = cover.faces.new([cover.verts.new((x, y, 0.12 + 0.03 * math.cos(x * 7) * math.cos(y * 5))) for x, y in ((i * 0.17 - 0.51, k * 0.19 - 0.38), (i * 0.17 - 0.34, k * 0.19 - 0.38), (i * 0.17 - 0.34, k * 0.19 - 0.19), (i * 0.17 - 0.51, k * 0.19 - 0.19))])
            f.material_index = (i + k) % 2
    sheet = bpy.data.meshes.new("cloth")
    cover.to_mesh(sheet)
    put(sheet, [white, cloth], Matrix())
    hoop = [(0.52 * math.cos(i / 9 * math.pi), 0, 0.05 + 0.44 * math.sin(i / 9 * math.pi)) for i in range(10)]
    tube(hoop, 0.04, dark, sides=5)
    ball(0.11, paint("#e8142f", gloss=0.8), place((0.22, -0.1, 0.2)), 8, 6)
    tube([(-0.3, 0.1, 0.12), (-0.42, 0.02, 0.32)], 0.06, paint("#e6a348", gloss=0.3), sides=7)


# What they break into
def plank():
    box((0.9, 0.08, 0.26), paint("#f0ab52", gloss=0.25), bevel=0.02)


def post():
    box((0.17, 0.17, 0.95), A, bevel=0.03)


def stave():
    box((0.23, 0.08, 1.0), paint("#e2953c", gloss=0.3), bevel=0.02)


def hoop():
    lathe([(0.37, -0.05), (0.43, -0.05), (0.43, 0.05), (0.37, 0.05), (0.37, -0.05)], A, sides=12)


def side():
    box((0.82, 0.05, 0.7), A, bevel=0.015)
    box((0.2, 0.07, 0.71), B, bevel=0.01)


def snowball():
    ball((0.24, 0.24, 0.22), paint(WHITE, gloss=0.25, glow=0.08), sides=9, rings=6)


# A broken corner, in the thing's own colour
def chunk():
    slab([(-0.2, -0.14), (0.16, -0.18), (0.22, 0.08), (0.02, 0.2), (-0.17, 0.1)], 0.13, A, bevel=0.03)


def apple():
    lathe([(0.05, -0.15), (0.13, -0.14), (0.18, 0.0), (0.15, 0.12), (0.04, 0.12)], paint("#ee2230", gloss=0.85), sides=10)
    tube([(0, 0, 0.08), (0.03, 0, 0.22)], 0.018, paint("#7a4a28"), sides=4)


MAKE = {"crate": crate, "ball": ball_, "duck": duck, "swim": swim, "pin": pin, "barrel": barrel, "balloon": balloon, "present": present, "lid": lid,
        "cone": cone, "taxi_barrel": taxi, "pizza": pizza, "slice": slice_, "pretzel": pretzel, "bagel": bagel, "hotdog": hotdog, "hotdog_cart": cart, "sign": sign, "hydrant": hydrant,
        "bauble": bauble, "cane": cane, "snowman": snowman, "ginger": ginger, "icecream": icecream, "popcorn": popcorn, "kernel": kernel,
        "spotlight": spotlight, "drum": drum, "hat": hat, "letter_n": letter, "letter_y": letter, "letter_c": letter,
        "pumpkin": pumpkin, "leaves": leaves, "leaf": leaf, "basket": basket,
        "parasol": parasol, "plank": plank, "post": post, "stave": stave, "hoop": hoop, "side": side, "snowball": snowball, "chunk": chunk, "apple": apple}
MAKE[entry["name"].removeprefix("prop_")]()
