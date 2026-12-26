# What stands on the slide: gates, fork arches, boards, boosters, the deck. x to the riders' right, facing them
exec(open("art/models/props/kit.py", encoding="utf-8").read())

WHITE, INK, STEEL, GOLD = "#ffffff", "#1d1c24", "#9aa3ad", "#ffc62e"
A, B = paint(WHITE, "A", 0.75), paint(WHITE, "B", 0.7)
steel, dark, white = paint(STEEL, gloss=0.75), paint("#4b525b", gloss=0.6), paint("#fbf8f0", gloss=0.55)
ink, gold = paint(INK, gloss=0.6), paint(GOLD, gloss=0.9, glow=0.5)
bright = paint(WHITE, gloss=0.5, glow=0.45)


# An outline in x and y pulled up along z, open at its ends
def pull(outline, along, paints, at=Matrix(), capped=False):
    bm = bmesh.new()
    rows = [[bm.verts.new((x, y, z)) for x, y in outline] for z in (0, along)]
    for i in range(len(outline)):
        j = (i + 1) % len(outline)
        bm.faces.new((rows[0][i], rows[0][j], rows[1][j], rows[1][i]))
    if capped:
        bm.faces.new(rows[0][::-1])
        bm.faces.new(rows[1])
    mesh = bpy.data.meshes.new("part")
    bm.to_mesh(mesh)
    return put(mesh, [paints], at)


def around(radius, sides, start=0.0):
    return [(radius * math.cos(a), radius * math.sin(a)) for a in ((i + start) / sides * math.tau for i in range(sides))]


def rod(a, b, radius, paints, sides=3):
    along = Vector(b) - Vector(a)
    return pull(around(radius, sides), along.length, paints, Matrix.LocRotScale(Vector(a), along.to_track_quat("Z", "Y"), None))


# A square lattice mast of the kind that carries signs over a road, from a rim up to `high`
def tower():
    half, high = 0.42, 6.6
    for x in (-half, half):
        for y in (-half, half):
            pull(around(0.12, 4, 0.5), high, A, place((x, y, 0)))
    bays = 5
    for i in range(bays):
        low, top = 0.35 + i * 1.2, 0.35 + (i + 1) * 1.2
        way = 1 if i % 2 else -1
        for y in (-half, half):
            rod((-half * way, y, low), (half * way, y, top), 0.055, A)
        for x in (-half, half):
            rod((x, half * way, low), (x, -half * way, top), 0.055, A)
        box((half * 2 + 0.1, half * 2 + 0.1, 0.09), A, place((0, 0, top)), 0)
    box((1.35, 1.35, 0.16), dark, place((0, 0, 0.02)), 0.03)
    for x in (-0.55, 0.55):
        for y in (-0.55, 0.55):
            lathe([(0.1, 0.1), (0, 0.18)], steel, place((x, y, 0)), 5)
    box((1.15, 1.15, 0.14), A, place((0, 0, high)), 0.03)
    # The two-coloured globe of a subway entrance
    lathe([(0.2, high + 0.05), (0.16, high + 0.3)], dark, sides=8)
    lathe([(0.2, high + 0.28), (0.42, high + 0.45), (0.5, high + 0.72)], bright, sides=12)
    lathe([(0.5, high + 0.72), (0.42, high + 0.99), (0.22, high + 1.17), (0, high + 1.22)], paint(WHITE, "B", 0.8, 0.5), sides=12)


# A girder one metre from middle to end, stretched between the towers
def girder():
    for z in (-0.55, 0.55):
        for y in (-0.3, 0.3):
            pull(around(0.1, 4, 0.5), 2, A, place((-1, y, z), (0, 90, 0)))
    count = 8
    for i in range(count):
        a, b = -1 + 2 * i / count, -1 + 2 * (i + 1) / count
        way = 0.55 if i % 2 else -0.55
        for y in (-0.3, 0.3):
            rod((a, y, way), (b, y, -way), 0.035, A)


def bullet(color, x, z, y, radius, turn):
    lathe([(radius, 0), (radius, 0.05), (radius - 0.03, 0.08), (0, 0.08)], paint(color, gloss=0.6, glow=0.2), turn @ place((x, y, z), (90, 0, 0)), 20)


# The black enamel of the subway's signs, with its white line and its round line marks
def start():
    box((9.4, 0.5, 2.5), ink, bevel=0.08)
    pull([(-4.45, 0.94), (4.45, 0.94), (4.45, 1.03), (-4.45, 1.03)], 0.02, bright, place((0, -0.25, 0), (90, 0, 0)), True)
    words("START", 1.75, 0, bright, place((0, -0.28, -0.14)), detail=1)
    for color, x in (("#f0322d", -3.7), ("#1f6fe0", 3.7)):
        lathe([(0.72, 0), (0.7, 0.05), (0, 0.05)], paint(color, gloss=0.6, glow=0.25), place((x, -0.25, -0.14), (90, 0, 0)), 18)
    words("J", 1.05, 0, bright, place((-3.7, -0.32, -0.14)), detail=1)
    slab(star(0.56, 0.25), 0.06, gold, place((3.7, -0.32, -0.14)), 0)


def finish():
    box((9.4, 0.5, 2.9), ink, bevel=0.08)
    words("FINISH", 1.65, 0, gold, place((0, -0.28, 0)), detail=1)
    checks = bmesh.new()
    for low in (-1.32, 0.92):
        for i in range(23):
            x, z = -4.485 + i * 0.39, low + (i % 2) * 0.2
            checks.faces.new([checks.verts.new((px, -0.265, pz)) for px, pz in ((x, z), (x + 0.39, z), (x + 0.39, z + 0.2), (x, z + 0.2))])
    mesh = bpy.data.meshes.new("checks")
    checks.to_mesh(mesh)
    put(mesh, [bright], Matrix())


# A blown-up arch, as at the start of a fun run: fat tubes that pinch in at their seams
def arch():
    half, high, rim, thick, count = 3.8, 4.1, 2.1, 0.46, 9
    points, fat = [], []
    for i in range(count * 2 + 1):
        a = math.pi * i / (count * 2)
        points.append((half * math.cos(a), 0, rim + high * math.sin(a)))
    spine = tube(points, lambda t: thick * (1.0 if round(t * count * 2) % 2 else 0.86), [A, A, B, B], sides=9)
    for x in (-half, half):
        lathe([(0.62, -0.3), (0.62, 0.05), (0.48, 0.2)], dark, place((x, 0, rim)), 10)


# A fork's sign, like the round mark of a subway line, on the neck that holds it to its arch
def bulletin():
    face = paint(WHITE, "A", 0.6, 0.3)
    turn = place(turn=(90, 0, 0))
    lathe([(2.0, -0.2), (2.0, 0.2), (0, 0.2)], face, turn, 24)
    lathe([(0, -0.2), (2.0, -0.2)], face, turn, 24)
    lathe([(2.0, -0.26), (2.24, -0.26), (2.36, -0.14), (2.36, 0.14), (2.24, 0.26), (2.0, 0.26), (2.0, -0.26)], white, turn, 24)
    box((0.5, 0.3, 0.9), dark, place((0, 0, -2.6)), 0.05)


def mark_star():
    slab(star(1.6, 0.76, blunt=0.07), 0.4, gold, bevel=0.12)


# A ribbon of slide that goes right over
def mark_loop():
    points = [(-1.75, -0.05, -1.05), (-1.0, -0.08, -1.12)]
    for i in range(17):
        a = math.tau * i / 16
        points.append((1.02 * math.sin(a), -0.12 + 0.024 * i, 0.08 - 1.12 * math.cos(a)))
    points += [(1.0, 0.24, -1.12), (1.75, 0.2, -1.05)]
    tube(points, 0.3, gold, sides=7)


def mark_arrow():
    slab([(-0.5, -1.35), (0.5, -1.35), (0.5, 0.1), (1.3, 0.1), (0, 1.5), (-1.3, 0.1), (-0.5, 0.1)], 0.36, bright, bevel=0.08)


def vee(wide, high, fat, depth, paints, at=Matrix(), bevel=0.06):
    slab([(-wide, -high), (0, 0), (wide, -high), (wide, -high + fat), (0, fat), (-wide, -high + fat)], depth, paints, at, bevel)


def mark_chevron():
    for z in (-0.95, 0.15):
        vee(1.25, 0.8, 0.72, 0.36, bright, place((0, 0, z + 0.2)), 0.08)


# A comic book's bang. What there is to smash goes in front of it
def mark_burst():
    random_out = [1.75, 1.5, 1.8, 1.55, 1.7, 1.5, 1.8, 1.55, 1.75, 1.5, 1.8, 1.55]
    points = []
    for i, r in enumerate(random_out):
        a = i / 12 * math.tau
        points += [(r * math.sin(a), r * math.cos(a)), (1.12 * math.sin(a + math.pi / 12), 1.12 * math.cos(a + math.pi / 12))]
    slab(points, 0.16, gold, bevel=0.03)


# An outline in x and z as one flat face, turned to -y
def flat(outline, paints, at=Matrix()):
    bm = bmesh.new()
    face = bm.faces.new([bm.verts.new((x, 0, z)) for x, z in outline])
    face.normal_update()
    if face.normal.y > 0:
        face.normal_flip()
    mesh = bpy.data.meshes.new("flat")
    bm.to_mesh(mesh)
    put(mesh, [paints], at)


# The yellow chevron signs of a sharp bend, on two posts. Under 80 triangles the game never makes a rough copy, which
# would lose the chevrons
def board():
    for x in (-0.75, 0.75):
        pull(around(0.09, 4, 0.5), 1.4, steel, place((x, 0, -0.45)))
    box((2.75, 0.09, 1.75), ink, place((0, 0, 1.6)), 0)
    for turn in (0, 180):
        spin = place(turn=(0, 0, turn))
        out = -1 if turn else 1
        flat([(-1.29, -0.79), (1.29, -0.79), (1.29, 0.79), (-1.29, 0.79)], paint(WHITE, "A", 0.6, 0.12), spin @ place((0, -0.07, 1.6)))
        for x in (-0.62, 0.4):
            flat([(p * out, q) for p, q in ((x - 0.42, -0.62), (x + 0.12, -0.62), (x + 0.66, 0), (x + 0.12, 0.62), (x - 0.42, 0.62), (x + 0.12, 0))], ink, spin @ place((0, -0.1, 1.6)))


# A dash panel set into the slide. It lies in x and y, its front to -y, and its chevrons pulse in the game
def boost():
    bed, rail = paint("#10235e", gloss=0.8), paint("#eef2f7", gloss=0.8)
    box((2.5, 4.0, 0.1), bed, place((0, 0, 0.02)), 0)
    for x in (-1.36, 1.36):
        box((0.3, 4.3, 0.24), rail, place((x, 0, 0.06)), 0.07)
        for i in range(5):
            box((0.14, 0.42, 0.06), B, place((x, -1.6 + i * 0.8, 0.19)), 0)
    for y in (-2.1, 2.1):
        box((2.5, 0.16, 0.16), rail, place((0, y, 0.04)), 0.05)


# Pulled along z so that it lies on the panel
def boost_chevron():
    vee(1.05, 0.62, 0.5, 0.12, paint(WHITE, "A", 0.6, 0.6), place(turn=(-90, 0, 0)), 0.04)


def marker():
    steps = [(0.13, i * 0.42) for i in range(7)]
    lathe(steps, [A, B, A, B, A, B], sides=8)
    ball(0.21, paint(WHITE, "A", 0.9), place((0, 0, 2.66)), 10, 6)


# Streams along +x from the pole
def flag():
    count = 4
    bm = bmesh.new()
    rows = []
    for i in range(count + 1):
        t = i / count
        x, half, y = 0.12 + 1.35 * t, 0.44 * (1 - t * 0.92), 0.09 * math.sin(t * 5.5)
        rows.append([(x, y, 2.02 + half), (x, y, 2.02 - half)])
    for side in (1, -1):
        for a, b in zip(rows, rows[1:]):
            face = [(a[1]), (b[1]), (b[0]), (a[0])]
            bm.faces.new([bm.verts.new((x, y - 0.012 * side, z)) for x, y, z in (face if side > 0 else face[::-1])])
    mesh = bpy.data.meshes.new("flag")
    bm.to_mesh(mesh)
    put(mesh, [paint(WHITE, "A", 0.35)], Matrix())


# The start's platform runs back from the slide's top: a boardwalk on red beams, with a rail round it
def deck():
    half, long = 7.4, 8.0
    woods = [paint(c, gloss=0.25) for c in ("#d99a58", "#cf8d4b", "#e0a566")]
    count = 9
    for i in range(count):
        box((half * 2, long / count - 0.04, 0.1), woods[i * 2 % 3], place((0, -(i + 0.5) * long / count, -0.05)), 0)
    red = paint("#e8262b", gloss=0.7)
    for y in (-0.15, -long + 0.15):
        box((half * 2 + 0.15, 0.3, 0.7), red, place((0, y, -0.52)), 0)
    for x in (-half + 0.1, half - 0.1):
        box((0.3, long, 0.7), red, place((x, -long / 2, -0.52)), 0)
    box((half * 2 - 0.6, long - 0.6, 0.12), dark, place((0, -long / 2, -0.7)), 0)
    corners = [(-half, -0.3), (-half, -long / 2), (-half, -long), (-half / 3, -long), (half / 3, -long), (half, -long), (half, -long / 2), (half, -0.3)]
    corners = [(x * 0.975, max(y, -long + 0.2)) for x, y in corners]
    for x, y in corners:
        pull(around(0.11, 4, 0.5), 1.25, steel, place((x, y, 0)))
        ball(0.17, paint(WHITE, "A", 0.85, 0.2), place((x, y, 1.33)), 6, 3)
    for (x, y), (u, v) in zip(corners, corners[1:]):
        for z, r in ((1.12, 0.075), (0.6, 0.045)):
            rod((x, y, z), (u, v, z), r, B if z > 1 else steel, 4 if z > 1 else 3)


# Pillars are of rolled steel. One metre long up from the origin and one in radius, stretched to fit
def h_section():
    out, web, lip = 1.0, 0.16, 0.7
    return [(-out, -out), (out, -out), (out, -lip), (web, -lip), (web, lip), (out, lip), (out, out), (-out, out), (-out, lip), (-web, lip), (-web, -lip), (-out, -lip)]


def steel_leg():
    pull(h_section(), 1, A)


# Along x, for under the slide
def steel_beam():
    pull([(x * 0.5, y * 0.5) for x, y in h_section()], 1, A, place((-0.5, 0, 0), (0, 90, 0)), True)


def steel_brace():
    pull([(-1, -1), (1, -1), (1, 1), (-1, 1)], 1, A)


def stud(size, paints, at):
    lathe([(size, 0), (0, size * 0.8)], paints, at, 4, start=0.5)


# Where two lengths of a leg are bolted together
def steel_joint():
    box((2.5, 2.5, 1), A, place((0, 0, 0.5)), 0)
    for side in (0, 180):
        for x in (-0.7, 0.7):
            for z in (0.25, 0.75):
                stud(0.24, B, place(turn=(0, 0, side)) @ place((x, -1.25, z), (90, 0, 0), (1, 0.45, 1)))


# In metres, for a leg half a metre thick: its base plate on a block of concrete, held by fins and bolts
def steel_foot():
    box((2.6, 2.6, 1.6), paint("#c9c4ba", gloss=0.1), place((0, 0, -0.2)), 0.12)
    box((1.9, 1.9, 0.14), A, place((0, 0, 0.67)), 0)
    for i in range(4):
        spin = place(turn=(0, 0, 45 + i * 90))
        slab([(0.2, 0.74), (1.15, 0.74), (0.2, 1.7)], 0.1, A, spin, 0)
        lathe([(0.13, 0.74), (0.13, 0.9), (0, 0.9)], B, place(turn=(0, 0, i * 90)) @ place((0.75, 0, 0)), 6)


MAKE = {
    "steel_leg": steel_leg, "steel_beam": steel_beam, "steel_brace": steel_brace, "steel_joint": steel_joint, "steel_foot": steel_foot,
    "gate_tower": tower, "gate_girder": girder, "gate_start": start, "gate_finish": finish, "fork_arch": arch, "fork_sign": bulletin,
    "mark_star": mark_star, "mark_loop": mark_loop, "mark_arrow": mark_arrow, "mark_chevron": mark_chevron, "mark_burst": mark_burst,
    "board": board, "boost": boost, "boost_chevron": boost_chevron, "marker": marker, "pennant": flag, "deck": deck,
}
MAKE[entry["name"]]()
