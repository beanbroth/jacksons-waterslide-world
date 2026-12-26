# Buildings after photographs of New York's own, as slim boxes with windows drawn by the shaders. Each is far taller than
# it is wanted, to stand sunk in the ground with its roof at any height. The recipe says which paints take a tint
import math
import parts
from parts import box, loft, paint, parapet, post, ring, tank, words

parts.fresh()
wall, trim, roof = paint("wall"), paint("trim"), paint("roof")
dark, steel, wood, cap = paint("dark"), paint("steel"), paint("wood"), paint("cap")
TOP = 260


def brick():
    box(0, 0, 0, 18, 18, TOP, wall, roof)
    box(0, -0.2, TOP - 1.6, 19, 18.8, 0.9, trim)
    parapet(18.2, 18.2, TOP - 0.7, 1.5, 0.5, trim)
    box(4.5, 4, TOP, 5, 5, 3.4, wall, roof)
    tank(-3.8, 2.5, TOP, 2.1, wood, steel, cap)
    box(5, -4.5, TOP, 3, 2.4, 1.6, steel)


def loft_house():
    box(0, 0, 0, 22, 18, TOP, wall, roof)
    for z in (0.5, 24, 48):
        box(0, -0.25, TOP - z - 1.2, 23, 19, 0.8, trim)
    parapet(22.4, 18.4, TOP - 0.7, 1.7, 0.5, trim)
    box(-6, 4, TOP, 6, 6, 4, wall, roof)
    tank(5, 1, TOP, 2.4, wood, steel, cap)


def step():
    for w, d, z, h in ((26, 22, 0, TOP - 44), (21, 18, TOP - 44, 20), (16, 14, TOP - 24, 14), (11, 10, TOP - 10, 10)):
        box(0, 0, z, w, d, h, wall, roof)
        box(0, 0, z + h - 1.2, w + 0.7, d + 0.7, 0.9, trim)
    box(0, 0, TOP, 6, 6, 5, wall, roof)
    post(0, 0, TOP + 5, 0.5, 0.08, 14, steel, 5)


def crown():
    box(0, 0, 0, 20, 20, TOP - 18, wall, roof)
    box(0, 0, TOP - 19, 21, 21, 1.2, trim)
    box(0, 0, TOP - 18, 16, 16, 12, wall, roof)
    box(0, 0, TOP - 6.6, 17, 17, 0.8, trim)
    low, mid = [(-8, -8), (8, -8), (8, 8), (-8, 8)], [(-5, -5), (5, -5), (5, 5), (-5, 5)]
    loft(low, mid, TOP - 6, TOP + 4, cap)
    loft(mid, [(x * 0.1, y * 0.1) for x, y in mid], TOP + 4, TOP + 15, cap)
    post(0, 0, TOP + 14, 0.35, 0.05, 9, steel, 5)
    for x in (-1, 1):
        for y in (-1, 1):
            post(x * 9, y * 9, TOP - 18, 0.9, 0.1, 5, cap, 4)


def deco():
    box(0, 0, 0, 24, 22, TOP - 60, wall, roof)
    box(0, 0, TOP - 60, 20, 18, 34, wall, roof)
    box(0, 0, TOP - 26, 15, 13, 18, wall, roof)
    box(0, 0, TOP - 8, 10, 8, 8, wall, roof)
    for w, d, z in ((24, 22, TOP - 60), (20, 18, TOP - 26), (15, 13, TOP - 8)):
        box(0, 0, z - 1, w + 0.6, d + 0.6, 0.9, trim)
        for x in (-1, 1):
            box(x * (w / 2 - 1), 0, z, 1.4, d - 1, 2, trim)
    post(0, 0, TOP, 3.2, 2.2, 5, trim, 8)
    post(0, 0, TOP + 5, 0.9, 0.06, 22, steel, 6)


def slab():
    box(0, 0, 0, 24, 20, TOP, wall, roof)
    parapet(24.2, 20.2, TOP - 0.4, 1.4, 0.4, trim)
    box(2, 0, TOP, 14, 11, 5, trim, roof)
    box(-8, 3, TOP, 4, 5, 2.4, steel)
    post(5, 0, TOP + 5, 0.3, 0.05, 16, steel, 4)


def slant():
    out = [(-11, -11), (11, -11), (11, 11), (-11, 11)]
    box(0, 0, 0, 22, 22, TOP - 20, wall, roof)
    verts = [(x, y, TOP - 20) for x, y in out] + [(-11, 11, TOP), (11, 11, TOP)]
    parts.solid(verts, [(2, 3, 4, 5), (1, 2, 5), (3, 0, 4)], wall)
    parts.solid(verts, [(0, 1, 5, 4)], trim)


# Stretched to any size under and behind other buildings
def shaft():
    box(0, 0, 0, 10, 10, 100, wall, roof)


# The broad roof the slide starts on
def rooftop():
    box(0, 0, 0, 44, 44, TOP, wall, roof)
    parapet(44.6, 44.6, TOP - 1, 2.2, 0.8, trim)
    for x, y, w, d, h in ((-17, 14, 5, 7, 3), (17, 16, 6, 5, 2.4), (17, -12, 4, 6, 1.8), (-18, -14, 4, 4, 1.8), (-17, 0, 3, 3, 1.4)):
        box(x, y, TOP, w, d, h, trim, steel)
    for x in (-15, 15):
        post(x, -5, TOP, 0.5, 0.5, 1.6, steel, 6)
        post(x, -5, TOP + 1.6, 0.9, 0.2, 0.5, steel, 6)


# A theatre district tower with the street's name down its front in lights
def broadway():
    box(0, 0, 0, 26, 24, TOP, wall, roof)
    parapet(26.4, 24.4, TOP - 0.8, 2, 0.6, trim)
    tank(6, 4, TOP, 2.4, paint("wood"), steel, paint("cap"))
    box(0, -12.6, TOP - 76, 12.4, 1.6, 84, paint("bulbs"))
    box(0, -13.3, TOP - 75, 10.4, 0.6, 82, paint("board"))
    for i, letter in enumerate("BROADWAY"):
        words(letter, 0, TOP + 1.6 - i * 10.1, 11.5, -13.75, paint("letters"), 8.4)


# The red steps on a roof of their own, under a wall of screens
def square():
    box(0, 0, 0, 40, 36, TOP - 14, wall, roof)
    parapet(40.4, 36.4, TOP - 14.6, 1.6, 0.6, trim)
    for i in range(10):
        box(0, -12 + i * 1.9, TOP - 14, 26, 1.9, 1 + i * 0.95, paint("red"), paint("glass"))
    box(0, 12, TOP - 14, 34, 9, 26, paint("dark"))
    box(0, 7.3, TOP + 8, 32, 0.6, 3.2, paint("bulbs"))
    words("TIMES SQUARE", 0, TOP + 9.6, 3.4, 6.85, paint("letters"), 29)


{f.__name__: f for f in (brick, loft_house, step, crown, deco, slab, slant, shaft, rooftop, broadway, square)}[entry["shape"]]()
