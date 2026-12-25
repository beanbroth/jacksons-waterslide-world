# New York's landmarks after photographs of them, simplified to what makes each known at a glance
import math
import parts
from parts import bar, box, loft, paint, post, slab, solid

parts.fresh()
stone, trim, steel, dark, roof = paint("stone"), paint("trim"), paint("steel"), paint("dark"), paint("roof")
light, red, blue = paint("light"), paint("red"), paint("blue")


# Pale brick with dark corners, and a crown of seven steel arches one inside the other, each with its triangular windows
def chrysler():
    box(0, 0, 0, 62, 56, 58, stone, roof)
    box(0, 0, 58, 50, 44, 34, stone, roof)
    box(0, 0, 92, 34, 34, 118, stone, roof)
    for x in (-1, 1):
        for y in (-1, 1):
            box(x * 16.6, y * 16.6, 58, 4.6, 4.6, 146, trim)
            post(x * 18, y * 18, 196, 2.6, 0.4, 7, steel, 5)
    box(0, 0, 192, 36, 36, 3.5, trim)
    base = 203
    for tier in range(7):
        half = 16.2 * (1 - 0.115 * tier) - 0.3 * tier
        foot, rise = base + 8.2 * tier, 19 - 0.9 * tier
        arch = [(half * math.cos(a), foot + rise * math.sin(a) ** 0.85) for a in (math.pi * i / 10 for i in range(11))]
        outline = [(half, base - 4)] + arch + [(-half, base - 4)]
        slab(outline, -half, half * 2, steel)
        slab(outline, -half, half * 2, steel)
        bpy.context.scene.collection.objects[-1].rotation_euler.z = math.pi / 2
        if tier > 5:
            continue
        for face in range(4):
            for i in range(5 - tier // 3):
                count = 5 - tier // 3
                a = math.pi * (i + 1) / (count + 1)
                r = (half * 0.8, rise * 0.8)
                size = 2.3 - 0.2 * tier
                at = (r[0] * math.cos(a), foot + r[1] * math.sin(a) ** 0.85)
                out = (math.cos(a), math.sin(a))
                side = (-out[1], out[0])
                points = [(at[0] + out[0] * size, at[1] + out[1] * size)] + [
                    (at[0] - out[0] * size * 0.5 + side[0] * s * size * 0.75, at[1] - out[1] * size * 0.5 + side[1] * s * size * 0.75) for s in (1, -1)]
                y = -half - 0.25
                turn = face * math.pi / 2
                corners = [(x * math.cos(turn) - y * math.sin(turn), x * math.sin(turn) + y * math.cos(turn), z) for x, z in points]
                solid(corners, [(0, 1, 2)], light)
    post(0, 0, base + 60, 4.4, 1.7, 16, steel, 8)
    post(0, 0, base + 76, 1.7, 0.1, 42, steel, 6)


# Two granite towers with a pair of pointed arches each, the main cables, hangers, and stays fanning from the towers
def bridge():
    half, deck, top = 130, 36, 84
    for x in (-half, half):
        for y in (-13, 0, 13):
            box(x, y, 0, 13, 7 if y else 6, deck + 26, stone)
        box(x, 0, 0, 15, 36, 9, stone)
        cut = []
        for middle in (6.25, -6.25):
            cut += [(middle + 3.3, deck + 18), (middle + 2.4, deck + 25), (middle, deck + 31), (middle - 2.4, deck + 25), (middle - 3.3, deck + 18)]
        outline = [(16.5, top - 5), (-16.5, top - 5), (-16.5, deck + 18)] + cut[::-1] + [(16.5, deck + 18)]
        slab(outline, -6.5, 13, stone)
        part = bpy.context.scene.collection.objects[-1]
        part.rotation_euler.z, part.location.x = math.pi / 2, x
        box(x, 0, top - 5, 15.5, 35.5, 2.4, trim)
        box(x, 0, top - 2.6, 13, 33, 2.6, stone)
        box(x, 0, top, 0.5, 0.5, 12, steel)
        box(x + 4.2, 0, top + 6.6, 8, 0.25, 5, red)
        box(x + 1.8, -0.1, top + 9.2, 3.2, 0.45, 2.4, blue)
    box(0, 0, deck, 560, 25, 2.6, trim, dark)
    for y in (-12.4, 12.4):
        box(0, y, deck + 2.6, 560, 0.5, 1.3, steel)

    def cable(x):
        if abs(x) <= half:
            return deck + 6 + (top - 3 - deck - 6) * (x / half) ** 2
        return deck + 3 + (top - 3 - deck - 3) * max(0.0, 1 - (abs(x) - half) / 125) ** 1.35
    for y in (-11, 11):
        steps = [-255 + i * 15 for i in range(35)]
        for a, b in zip(steps, steps[1:]):
            bar((a, y, cable(a)), (b, y, cable(b)), 1.3, steel)
        for x in steps[2:-2]:
            if abs(abs(x) - half) > 8:
                bar((x, y, deck + 2), (x, y, cable(x)), 0.4, steel)
        for tower in (-half, half):
            for way in (-1, 1):
                for reach in (22, 42, 62):
                    bar((tower, y, top - 6), (tower + way * reach, y, deck + 2), 0.35, steel)


# Eight tall triangles of glass, from a square foot to a square roof turned by an eighth, and a mast
def wtc():
    box(0, 0, 0, 61, 61, 56, stone, roof)
    r, t = 30.5, 30.5
    low = [(-r, -r, 56), (r, -r, 56), (r, r, 56), (-r, r, 56)]
    high = [(0, -t, 400), (t, 0, 400), (0, t, 400), (-t, 0, 400)]
    for i in range(4):
        j = (i + 1) % 4
        solid([low[i], low[j], high[i]], [(0, 1, 2)], stone)
        solid([low[j], high[j], high[i]], [(0, 1, 2)], trim)
    solid(high, [(0, 1, 2, 3)], roof)
    post(0, 0, 400, 13, 13, 6, steel, 12)
    post(0, 0, 406, 2.4, 0.3, 118, steel, 6)


# The flat iron: a wedge of limestone with a rounded nose
def flatiron():
    nose = [(1.6 * math.cos(a), -24 + 1.6 * math.sin(a)) for a in (math.pi * (1 + i / 4) for i in range(5))]
    plan = nose + [(12.5, 24), (-12.5, 24)]
    grown = [(x * 1.08, y * 1.03) for x, y in plan]
    loft(plan, plan, 0, 14, trim)
    loft(grown, grown, 14, 15.4, trim)
    loft(plan, plan, 15.4, 74, stone)
    loft(grown, grown, 74, 75.4, trim)
    loft(plan, plan, 75.4, 82, stone)
    loft([(x * 1.02, y) for x, y in plan], [(x * 1.18, y * 1.06) for x, y in plan], 82, 85.5, trim, roof)


# A tapering pole on a stepped tower with the crystal ball that comes down at New Year
def ball():
    box(0, 0, 0, 16, 20, 86, dark, roof)
    box(0, -10.4, 6, 14, 0.8, 76, stone)
    for i in range(4):
        box(0, -11, 14 + i * 19, 15, 0.5, 1, trim)
    box(0, 0, 86, 10, 12, 5, trim, roof)
    post(0, 0, 91, 0.7, 0.3, 24, steel, 6)
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2, radius=4.2, location=(0, 0, 105))
    bpy.context.object.data.materials.append(light)


{f.__name__: f for f in (chrysler, bridge, wtc, flatiron, ball)}[entry["shape"]]()
