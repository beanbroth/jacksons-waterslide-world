# Small things along New York's streets, and its signs, whose jokes are our own
import math
import parts
from parts import bar, box, loft, paint, post, slab, solid, words

parts.fresh()
wall, trim, dark, steel, light = paint("wall"), paint("trim"), paint("dark"), paint("steel"), paint("light")
red, white, yellow, green, blue = paint("red"), paint("white"), paint("yellow"), paint("green"), paint("blue")
SIGNS = {
    "sign_pizza": ("PIZZA\nBIGGER THAN\nYOUR HEAD", "red", "white"),
    "sign_splash": ("SPLASH!\nTHE MUSICAL", "blue", "yellow"),
    "sign_ducks": ("DUCKS\nON BROADWAY", "yellow", "blue"),
    "sign_open": ("OPEN\n25 HOURS", "green", "white"),
}
SHOWS = {
    "show_king": ("THE\nSLIDE KING", "blue"),
    "show_splash": ("SPLASH!\nTHE MUSICAL", "red"),
    "show_cats": ("CATS IN\nTHE WATER", "green"),
}


# Iron landings and ladders up the front of a house, its back against the wall at y = 0
def escape():
    for floor in range(4):
        z = floor * 3.8
        box(0, -0.75, z, 5.4, 1.5, 0.16, dark)
        for up in (0.55, 1.05):
            bar((-2.7, -1.5, z + up), (2.7, -1.5, z + up), 0.1, dark)
            for x in (-2.7, 2.7):
                bar((x, -1.5, z + up), (x, 0, z + up), 0.1, dark)
        for x in (-2.7, -0.9, 0.9, 2.7):
            bar((x, -1.5, z), (x, -1.5, z + 1.1), 0.1, dark)
        if floor < 3:
            way = 1 if floor % 2 else -1
            for y in (-1.15, -0.55):
                bar((-1.9 * way, y, z), (1.6 * way, y, z + 3.8), 0.13, dark)
            for i in range(1, 7):
                t = i / 7
                box((-1.9 + 3.5 * t) * way, -0.85, z + 3.8 * t, 0.4, 0.6, 0.07, dark)


# A silver cart with a striped umbrella and a hot dog on top
def hotdog():
    box(0, 0, 0.55, 2.3, 1.2, 1.0, steel, white)
    box(0, -0.62, 0.85, 1.9, 0.06, 0.55, red)
    words("HOT DOGS", 0, 1.13, 0.42, -0.67, yellow, 1.7)
    for x in (-0.75, 0.75):
        for y in (-0.62, 0.62):
            wheel = [(x + 0.38 * math.cos(a), 0.4 + 0.38 * math.sin(a)) for a in (math.tau * i / 8 for i in range(8))]
            slab(wheel, y - 0.06, 0.12, dark)
    bar((0.2, 0, 1.5), (0.2, 0, 2.7), 0.09, steel)
    for i in range(8):
        a, b = math.tau * i / 8, math.tau * (i + 1) / 8
        rim = [(0.2 + 1.7 * math.cos(t), 1.7 * math.sin(t), 2.55) for t in (a, b)]
        solid(rim + [(0.2, 0, 3.2)], [(0, 1, 2), (0, 2, 1)], red if i % 2 else yellow)
    for y, z, thick, long, material in ((0, 3.4, 0.62, 1.7, trim), (0, 3.62, 0.42, 2.2, red)):
        bar((0.2 - long / 2, y, z), (0.2 + long / 2, y, z), thick, material)
        for side in (-1, 1):
            tip = [(0.2 + side * long / 2, y + thick / 2 * sy, z + thick / 2 * sz) for sy, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
            solid(tip, [(0, 1, 2, 3) if side > 0 else (3, 2, 1, 0)], material)


# A cast iron lamp with a glass head
def lamp():
    post(0, 0, 0, 0.32, 0.2, 0.9, dark, 6)
    post(0, 0, 0.9, 0.1, 0.08, 3.6, dark, 5)
    post(0, 0, 4.5, 0.2, 0.34, 0.75, light, 6)
    post(0, 0, 5.25, 0.42, 0.05, 0.4, dark, 6)


BLADES = {
    "blade_theatre": ("THEATRE", "wall", "yellow"),
    "blade_hotel": ("HOTEL", "blue", "white"),
    "blade_pizza": ("PIZZA", "red", "yellow"),
    "blade_noodle": ("NOODLES", "green", "yellow"),
}


# A tall sign that stands out from a wall at y = 0 and reads from up and down the street, its middle at the origin
def blade():
    text, back, front = BLADES[entry["name"]]
    tall = len(text) * 1.45 + 0.6
    box(0, -1.15, -tall / 2, 0.44, 1.5, tall, light)
    box(0, -1.15, -tall / 2 + 0.16, 0.54, 1.2, tall - 0.32, paint(back))
    for z in (-tall / 2 + 0.6, tall / 2 - 0.8):
        box(0, -0.2, z, 0.2, 0.5, 0.2, dark)
    for i, letter in enumerate(text):
        for side in (-1, 1):
            words(letter, side * 0.29, tall / 2 - 1.05 - i * 1.45, 1.65, -1.15, paint(front), 1.05, side * math.pi / 2)


# The Stars and Stripes on a pole out from a wall at y = 0
def flag():
    bar((0, 0, 0), (0, -1.85, 0.5), 0.12, steel)

    # Each side is its own sheet, a little off the middle, as only the fronts of faces are drawn
    def patch(a, b, top, low, x, material):
        solid([(x, -a, top), (x, -b, top), (x, -b, low), (x, -a, low)], [(0, 1, 2, 3) if x < 0 else (3, 2, 1, 0)], material)
    for x in (-0.03, 0.03):
        for i in range(7):
            a = 0.3 + i * 0.21
            patch(a, a + 0.21, 0.2, -2.7, x, white if i % 2 else red)
        patch(0.3, 1.14, 0.2, -0.95, x * 1.6, blue)
        for i in range(6):
            y, z = 0.44 + 0.27 * (i % 3), -0.1 - 0.5 * (i // 3)
            patch(y, y + 0.12, z, z - 0.12, x * 2.2, white)


# The same on a tall pole, flying sideways in folds
def flag_pole():
    post(0, 0, 0, 0.16, 0.08, 9, steel, 6)
    post(0, 0, 9, 0.2, 0.05, 0.3, yellow, 6)
    fold = [(0.1, 0), (1.5, -0.3), (2.9, 0.25), (4.4, -0.1)]
    for lift in (-0.04, 0.04):
        order = [(3, 2, 1, 0) if lift < 0 else (0, 1, 2, 3)]

        def sheet(a, b, top, low, off, material):
            solid([(a[0], a[1] + off, top), (b[0], b[1] + off, top), (b[0], b[1] + off, low), (a[0], a[1] + off, low)], order, material)
        for i in range(7):
            top = 8.8 - i * 0.36
            for a, b in zip(fold, fold[1:]):
                sheet(a, b, top, top - 0.36, lift, white if i % 2 else red)
        sheet(fold[0], fold[1], 8.82, 7.36, lift * 2, blue)


# A plain car for far below
def cab():
    box(0, 0, 0.35, 2.0, 5.0, 0.85, wall)
    box(0, 0.3, 1.2, 1.7, 2.6, 0.7, dark, wall)
    box(0, 0.2, 1.9, 0.5, 0.9, 0.35, light)


# An airship that wishes everyone well
def blimp():
    rings = 9
    for i in range(rings):
        a, b = math.pi * i / rings, math.pi * (i + 1) / rings
        turned = [[(2.9 * math.sin(t) * math.cos(u), -9.5 * math.cos(t), 2.9 * math.sin(t) * math.sin(u)) for u in (math.tau * k / 10 for k in range(10))] for t in (a, b)]
        verts = turned[0] + turned[1]
        solid(verts, [(k, (k + 1) % 10, 10 + (k + 1) % 10, 10 + k) for k in range(10)], red if i in (0, 8) else yellow if i in (1, 7) else white)
    for turn in range(4):
        a = turn * math.pi / 2 + math.pi / 4
        out = (math.cos(a), math.sin(a))
        solid([(out[0] * r, y, out[1] * r) for r, y in ((1.2, 6.2), (3.6, 7.6), (3.6, 9.6), (0.6, 9.2))], [(0, 1, 2, 3), (3, 2, 1, 0)], red)
    box(0, -0.6, -3.7, 1.3, 3.6, 1.2, blue)
    for side in (-1, 1):
        words("SLIDE ON!", side * 3.0, 0, 2.3, -0.2, red, 9.5, side * math.pi / 2)


# A round pipe the steam comes out of, striped orange and white
def steam():
    for i in range(5):
        post(0, 0, i * 0.8, 0.5, 0.5, 0.8, paint("orange") if i % 2 == 0 else white, 8)


# Washing hung between the houses on both sides, 26 metres across
def laundry():
    sag = [(x, 0, 0.012 * x * x - 2) for x in range(-13, 14, 2)]
    for a, b in zip(sag, sag[1:]):
        bar(a, b, 0.09, dark)
    colors = (red, white, yellow, blue, white, green, red, white, blue, yellow)
    for i, color in enumerate(colors):
        x = -10.4 + i * 2.3
        z = 0.012 * x * x - 2
        if i % 3 == 0:
            shape = [(-0.45, 0), (0.45, 0), (0.95, -0.45), (0.7, -0.8), (0.42, -0.6), (0.42, -1.6), (-0.42, -1.6), (-0.42, -0.6), (-0.7, -0.8), (-0.95, -0.45)]
        elif i % 3 == 1:
            shape = [(-0.8, 0), (0.8, 0), (0.8, -1.9), (-0.8, -1.9)]
        else:
            shape = [(-0.42, 0), (0.42, 0), (0.5, -1.8), (0.1, -1.8), (0, -0.7), (-0.1, -1.8), (-0.5, -1.8)]
        slab([(x + px, z + pz) for px, pz in shape], -0.05, 0.1, color)


# Round paper lanterns and little flags across the street, for Chinatown and Little Italy
def lanterns():
    sag = [(x, 0, 0.012 * x * x - 2) for x in range(-13, 14, 2)]
    for a, b in zip(sag, sag[1:]):
        bar(a, b, 0.08, dark)
    for i in range(6):
        x = -10 + i * 4
        z = 0.012 * x * x - 2
        post(x, 0, z - 0.35, 0.35, 0.35, 0.3, yellow, 6)
        post(x, 0, z - 0.95, 0.95, 0.4, 0.6, light, 8)
        post(x, 0, z - 1.55, 0.4, 0.95, 0.6, light, 8)
        post(x, 0, z - 1.85, 0.12, 0.35, 0.3, yellow, 6)


def board(text, back, front):
    ground, ink = paint(back), paint(front)
    box(0, 0, 2.2, 12.6, 0.8, 7, dark)
    box(0, -0.45, 2.5, 12, 0.1, 6.4, ground)
    words(text, 0, 5.7, 2.3, -0.56, ink, 11)
    for x in (-4.5, 4.5):
        box(x, 0.9, 0, 0.4, 0.4, 8.5, steel)
        bar((x, 3.2, 0), (x, 1, 6), 0.3, steel)
        box(x, -1.0, 2.1, 0.5, 1.2, 0.2, light)


# A wall of lamps in a frame, its middle at the origin
def screen():
    box(0, 0.4, -5, 16, 0.8, 10, dark)
    box(0, 0, -4.6, 15.2, 0.3, 9.2, light)


# Lamps that spell out the news, its middle at the origin
def zipper():
    box(0, 0.4, -1.9, 19, 0.8, 3.8, dark)
    box(0, 0, -1.6, 18.4, 0.2, 3.2, light)


# What is on at a theatre: a lit board in chasing bulbs with a star on top
def show():
    text, ink = SHOWS[entry["name"]]
    box(0, 0, 1.4, 15, 1.4, 9.2, light, wall)
    box(0, -0.62, 2.3, 13.4, 0.3, 7.4, white)
    words(text, 0, 6.0, 2.9, -0.82, paint(ink), 12.6)
    for x in (-5, 5):
        box(x, 0.4, 0, 0.6, 0.6, 1.6, steel)
        bar((x, 3.4, 0), (x, 0.6, 7), 0.35, steel)
    star(0, 11.6, 1.9, 0.6)


def star(x, z, size, thick):
    rim = [(x + size * math.sin(a) * r, 0, z + size * math.cos(a) * r) for a, r in ((math.tau * i / 10, 1 if i % 2 == 0 else 0.45) for i in range(10))]
    solid(rim + [(x, -thick, z), (x, thick, z)], [(i, (i + 1) % 10, 10) for i in range(10)] + [((i + 1) % 10, i, 11) for i in range(10)], yellow)


# A green street sign hung on wires across the slide's canyon, 26 metres across
def street_sign():
    for z in (0.3, -1.9):
        bar((-13, 0, z + 0.7), (0, 0, z), 0.1, dark)
        bar((0, 0, z), (13, 0, z + 0.7), 0.1, dark)
    box(0, 0, -3.2, 13, 0.3, 3.3, white)
    box(0, 0, -3.0, 12.6, 0.4, 2.9, green)
    words("BROADWAY", 0, -1.55, 2.6, -0.24, white, 11.6)


# A theatre's canopy: chasing bulbs round a white board, with a blade of neon standing over it
def marquee():
    box(0, -2.6, 0, 15, 5.2, 3.2, white)
    for z in (-0.35, 3.2):
        box(0, -2.7, z, 15.6, 5.6, 0.7, light)
    words("SPLASH!\nTHE MUSICAL", 0, 1.6, 1.35, -5.3, red, 13)
    box(0, -1.6, 4.2, 2.6, 0.9, 15, wall)
    for x in (-1.45, 1.45):
        box(x, -1.6, 4.2, 0.3, 1.1, 15.2, light)
    for i, letter in enumerate("THEATRE"):
        words(letter, 0, 17.7 - i * 2, 2.3, -2.12, yellow, 1.9)
    solid([(1.0 * math.sin(math.tau * i / 10) * (2.4 if i % 2 == 0 else 1), -1.6, 21 + math.cos(math.tau * i / 10) * (2.4 if i % 2 == 0 else 1)) for i in range(10)] + [(0, -2.2, 21), (0, -1, 21)],
          [(i, (i + 1) % 10, 10) for i in range(10)] + [((i + 1) % 10, i, 11) for i in range(10)], yellow)


# The red glass steps people sit on
def steps():
    for i in range(9):
        box(0, i * 1.1, 0, 16, 1.1, 0.8 + i * 0.75, red, light)
    box(0, 12, 0, 16, 5, 6.6, dark)


if entry["shape"] == "board":
    board(*SIGNS[entry["name"]])
else:
    {f.__name__: f for f in (blade, flag, flag_pole, zipper, show, street_sign, cab, blimp, escape, hotdog, lamp, steam, laundry, lanterns, screen, marquee, steps)}[entry["shape"]]()
