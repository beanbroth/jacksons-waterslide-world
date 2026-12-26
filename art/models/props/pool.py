# The plaza round the pool at the end of an odd level. z up, facing -y, metres
exec(open("art/models/props/kit.py", encoding="utf-8").read())

WHITE, INK, STEEL = "#ffffff", "#1d1c24", "#a7b0ba"
A, B = paint(WHITE, "A", 0.6), paint(WHITE, "B", 0.25)
white, steel, ink = paint("#fbf8f0", gloss=0.5), paint(STEEL, gloss=0.7), paint(INK, gloss=0.6)
wood = paint("#d39a5c", gloss=0.25)


def face(bm, points, kind=0, flip=False):
    f = bm.faces.new([bm.verts.new(p) for p in (points[::-1] if flip else points)])
    f.material_index = kind
    return f


def mesh(bm, paints, at=Matrix()):
    m = bpy.data.meshes.new("part")
    bm.to_mesh(m)
    return put(m, paints, at)


# A sixteenth of the ring: a tiled lip over the water, paving with a band in it, and a clipped hedge with lights
def deck():
    paints = [paint(WHITE, "A", 0.85, 0.3), white, B, paint("#eeeef2", "B", 0.25), paint(WHITE, "A", 0.6, 0.3), paint("#cfc8c0", gloss=0.15), paint("#3f9d46", gloss=0.1), paint("#2f8038", gloss=0.1)]
    steps = [((26.0, -1.2), (26.0, 0.5), 0), ((26.0, 0.5), (26.3, 0.72), 1), ((26.3, 0.72), (27.3, 0.72), 1), ((27.3, 0.72), (27.3, 0.6), 1),
             ((27.3, 0.6), (35.2, 0.6), 2), ((35.2, 0.6), (36.4, 0.6), 4), ((36.4, 0.6), (45.4, 0.6), 2),
             ((45.4, 0.6), (45.4, 1.3), 5), ((45.4, 1.3), (45.7, 1.3), 5), ((45.7, 1.3), (45.8, 2.3), 7), ((45.8, 2.3), (47.2, 2.3), 6),
             ((47.2, 2.3), (47.3, 1.3), 7), ((47.3, 1.3), (47.6, 1.3), 5), ((47.6, 1.3), (47.6, -1.2), 5)]
    bm = bmesh.new()
    count = 4
    spot = lambda r, z, i: (r * math.sin((i / count - 0.5) * math.tau / 16), r * math.cos((i / count - 0.5) * math.tau / 16), z)
    for (r, z), (s, y), kind in steps:
        for i in range(count):
            shade_ = 3 if kind == 2 and i % 2 else kind
            face(bm, [spot(r, z, i), spot(r, z, i + 1), spot(s, y, i + 1), spot(s, y, i)], shade_)
    mesh(bm, paints)
    for i in range(4):
        a = ((i + 0.5) / 4 - 0.5) * math.tau / 16
        ball(0.17, paint(WHITE, "A", 0.5, 0.9), place((46.5 * math.sin(a), 46.5 * math.cos(a), 2.42)), 4, 2)


# Three rows of benches under a striped awning. The rows' heights and depths are those of STAND in lagoon.rs
def stand():
    rise, front, depth, half = 1.0, 1.6, 1.5, 5.4
    box((half * 2 + 0.5, 6.6, 0.5), steel, place((0, 0.0, 0.0)), 0)
    for row in range(3):
        y, top = -front + row * depth, 0.65 + row * rise
        box((half * 2, depth, top), paint("#dfe5ea", gloss=0.5), place((0, y, top / 2)), 0)
        box((half * 2 - 0.3, 0.62, 0.12), A, place((0, y + 0.3, top + 0.42)), 0)
    for x in (-half, half):
        for y, z in ((-2.6, 6.3), (2.6, 7.5)):
            box((0.18, 0.18, z), white, place((x, y, z / 2)), 0)
        box((0.08, 5.2, 0.1), white, place((x, 0, 3.7), (13, 0, 0)), 0)
    cloth = [paint(WHITE, "A", 0.3), paint(WHITE, gloss=0.3)]
    bm, count = bmesh.new(), 8
    lines = [(-3.4, 5.35), (-3.0, 6.15), (-1.2, 7.05), (1.0, 7.6), (3.0, 7.7)]
    for i in range(count):
        x, u = -5.9 + i * 11.8 / count, -5.9 + (i + 1) * 11.8 / count
        for (y, z), (v, w) in zip(lines, lines[1:]):
            quad = [(x, y, z), (u, y, z), (u, v, w), (x, v, w)]
            if y == -3.4:
                quad = [(x, y, z + 0.2), ((x + u) / 2, y, z), (u, y, z + 0.2), (u, v, w), (x, v, w)]
            face(bm, quad, i % 2)
            face(bm, quad, i % 2, True)
    mesh(bm, cloth)
    for i in range(count + 1):
        ball(0.16, paint("#ffe9a8", gloss=0.4, glow=1.0), place((-5.9 + i * 11.8 / count, -3.45, 5.75)), 4, 2)


# Four metres of lane line: floats strung on a rope, along y
def rope():
    for i in range(4):
        lathe([(0, -0.46), (0.23, -0.34), (0.23, 0.34), (0, 0.46)], paint("#f0393f" if i % 2 else WHITE, gloss=0.7), place((0, -1.5 + i, 0.05), (90, 0, 0)), 6)


# Its flag streams along +x
def flagpole():
    lathe([(0.55, 0.0), (0.5, 0.35), (0.14, 0.5), (0.09, 9.6)], [white, white, steel], sides=8)
    ball(0.26, paint("#ffc62e", gloss=0.9, glow=0.4), place((0, 0, 9.75)), 8, 6)
    bm, count = bmesh.new(), 5
    at = lambda t, z: (0.1 + 3.6 * t, 0.28 * math.sin(t * 6.0) * (0.3 + t), z - 0.25 * t)
    for i in range(count):
        s, t = i / count, (i + 1) / count
        for low, high, kind in ((7.2, 7.95, 0), (7.95, 8.65, 1), (8.65, 9.4, 0)):
            quad = [at(s, low), at(t, low), at(t, high), at(s, high)]
            face(bm, quad, kind)
            face(bm, quad, kind, True)
    mesh(bm, [paint(WHITE, "A", 0.3, 0.1), paint(WHITE, "B", 0.3, 0.1)])


# Coloured bulbs on a cord from one flagpole to the next, along x
def lights():
    half, count, cord = 9.46, 10, paint("#2c2a33", gloss=0.3)
    at = lambda i: ((i / count * 2 - 1) * half, 5.3 + 1.6 * (i / count * 2 - 1) ** 2)
    bm = bmesh.new()
    for i in range(count):
        (x, z), (u, w) = at(i), at(i + 1)
        for a, b in ((0, 0.1), (0.1, 0)):
            face(bm, [(x, a, z), (u, a, w), (u, b, w + 0.07), (x, b, z + 0.07)])
    mesh(bm, [cord])
    for i in range(count):
        x, z = at(i + 0.5)
        color = [paint(WHITE, "A", 0.5, 0.9), paint("#ffe9a8", gloss=0.5, glow=1.0), paint(WHITE, "B", 0.5, 0.9)][i % 3]
        lathe([(0, 0.04), (0.3, -0.28), (0.0, -0.66)], color, place((x, 0.05, z)), 6)


# A lifeguard's chair of white boards, looking out over the water
def chair():
    for x in (-0.8, 0.8):
        for y, lean in ((-0.75, 10), (0.75, -10)):
            box((0.16, 0.16, 3.1), white, place((x, y * 1.25, 1.5), (lean, 0, 0)), 0)
        box((0.12, 1.9, 0.12), white, place((x, 0, 1.2)), 0)
    for z in (0.7, 1.4, 2.1):
        box((1.6, 0.1, 0.12), white, place((0, -1.12 + z * 0.17, z)), 0)
    box((2.1, 1.7, 0.16), paint("#f0322d", gloss=0.5), place((0, 0, 3.0)), 0)
    box((2.1, 0.16, 1.3), paint("#f0322d", gloss=0.5), place((0, 0.75, 3.7), (-8, 0, 0)), 0)
    cap = lathe([(1.6, 5.3), (1.5, 5.45), (0.0, 6.2)], paint("#f0322d", gloss=0.4), sides=10)
    cap.data.materials.append(white)
    for f in cap.data.polygons:
        f.material_index = int((math.atan2(f.center.x, -f.center.y) / math.tau + 1) * 10) % 2
    box((0.1, 0.1, 3.2), steel, place((0, 0.7, 4.4)), 0)


# A lounger beside its parasol
def lounger():
    box((1.1, 2.0, 0.14), A, place((0, -0.5, 0.55)), 0)
    box((1.1, 1.2, 0.14), A, place((0, 0.95, 0.95), (42, 0, 0)), 0)
    for x in (-0.45, 0.45):
        for y in (-1.3, 0.3):
            box((0.1, 0.1, 0.5), white, place((x, y, 0.25)), 0)
    cap = lathe([(1.9, 2.75), (1.8, 2.95), (0.0, 3.7)], paint(WHITE, "A", 0.4), place((1.7, 0.4, 0)), sides=10)
    cap.data.materials.append(white)
    for f in cap.data.polygons:
        f.material_index = int((math.atan2(f.center.x, -f.center.y) / math.tau + 1) * 10) % 2
    box((0.1, 0.1, 3.4), white, place((1.7, 0.4, 1.7)), 0)
    lathe([(0.45, 0.0), (0.4, 0.2), (0, 0.25)], steel, place((1.7, 0.4, 0)), 8)


# A blown-up yellow cab, afloat at z = 0
def taxi():
    yellow, glass, red = paint("#ffc20e", gloss=0.85), paint("#bfe9ff", gloss=0.9), paint("#f0322d", gloss=0.7)
    box((2.3, 4.6, 1.3), yellow, place((0, 0, 0.35)), 0.34, 2)
    box((2.0, 2.5, 1.2), yellow, place((0, 0.25, 1.45)), 0.3, 2, taper=0.82)
    for y, lean in ((-0.98, -13), (1.48, 13)):
        box((1.45, 0.1, 0.62), glass, place((0, y, 1.55), (lean, 0, 0)), 0)
    for x in (-1, 1):
        box((0.1, 0.85, 0.55), glass, place((x * 0.93, -0.25, 1.55), (0, -x * 9, 0)), 0)
        box((0.1, 0.85, 0.55), glass, place((x * 0.93, 0.8, 1.55), (0, -x * 9, 0)), 0)
        for i in range(10):
            y, z = -1.7 + i * 0.34, 0.47 + (i % 2) * 0.16
            check = bmesh.new()
            face(check, [(x * 1.165, y, z), (x * 1.165, y + 0.34, z), (x * 1.165, y + 0.34, z + 0.16), (x * 1.165, y, z + 0.16)], 0, x < 0)
            mesh(check, [ink])
        for y in (-1.4, 1.4):
            lathe([(0.62, 0), (0.62, 0.2), (0.4, 0.28), (0, 0.28)], [ink, ink, white], place((x * 1.02, y, 0.0), (0, 90 * x, 0)), 10)
        ball((0.3, 0.14, 0.3), white, place((x * 0.72, -2.3, 0.55)), 8, 5)
        ball((0.15, 0.08, 0.17), ink, place((x * 0.7, -2.42, 0.55)), 6, 4)
        box((0.4, 0.06, 0.2), red, place((x * 0.75, 2.3, 0.55)), 0)
    box((1.1, 0.4, 0.42), white, place((0, 0.2, 2.2)), 0.08)
    words("TAXI", 0.36, 0, ink, place((0, -0.02, 2.2)), detail=1)


{"pool_deck": deck, "pool_stand": stand, "pool_rope": rope, "pool_flag": flagpole, "pool_lights": lights, "pool_chair": chair, "pool_lounger": lounger, "float_taxi": taxi}[entry["name"]]()
