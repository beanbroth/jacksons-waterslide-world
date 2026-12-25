# Solids for the scripts here. Blender's axes: z up, the front of a building faces -y
import math
from pathlib import Path
import bpy
from mathutils import Matrix, Vector

_paints = {}


def fresh():
    _paints.clear()


def paint(name, color=(0.8, 0.8, 0.8)):
    if name not in _paints:
        material = bpy.data.materials.new(name)
        material.use_nodes = True
        material.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (*(c * c for c in color), 1)
        _paints[name] = material
    return _paints[name]


def solid(verts, faces, material, name="part"):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata([Vector(v) for v in verts], [], faces)
    mesh.materials.append(material)
    mesh.update()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    return obj


# From one level outline to another, both counterclockwise from above. `top` paints the lid
def loft(low, high, z0, z1, material, top=None, name="part"):
    n = len(low)
    verts = [(x, y, z0) for x, y in low] + [(x, y, z1) for x, y in high]
    sides = [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
    solid(verts, sides, material, name)
    solid(verts, [tuple(range(n, 2 * n))], top or material, name)


def box(x, y, z, w, d, h, material, top=None):
    out = [(x - w / 2, y - d / 2), (x + w / 2, y - d / 2), (x + w / 2, y + d / 2), (x - w / 2, y + d / 2)]
    loft(out, out, z, z + h, material, top)


def ring(r, sides, turn=0.0, x=0.0, y=0.0):
    return [(x + r * math.cos(turn + i * math.tau / sides), y + r * math.sin(turn + i * math.tau / sides)) for i in range(sides)]


def post(x, y, z, r0, r1, h, material, sides=6, top=None):
    loft(ring(r0, sides, 0.3, x, y), ring(r1, sides, 0.3, x, y), z, z + h, material, top)


# A raised rim round a flat roof
def parapet(w, d, z, high, thick, material, x=0.0, y=0.0):
    box(x, y - d / 2 + thick / 2, z, w, thick, high, material)
    box(x, y + d / 2 - thick / 2, z, w, thick, high, material)
    box(x - w / 2 + thick / 2, y, z, thick, d - 2 * thick, high, material)
    box(x + w / 2 - thick / 2, y, z, thick, d - 2 * thick, high, material)


# The wooden tank on a steel frame that stands on New York's roofs
def tank(x, y, z, size, wood, steel, cap):
    for sx in (-1, 1):
        for sy in (-1, 1):
            box(x + sx * size * 0.6, y + sy * size * 0.6, z, size * 0.14, size * 0.14, size * 1.3, steel)
    box(x, y, z + size * 1.3, size * 1.7, size * 1.7, size * 0.14, steel)
    post(x, y, z + size * 1.44, size, size * 0.94, size * 1.9, wood, 8)
    post(x, y, z + size * 3.3, size * 1.08, 0.02, size * 0.75, cap, 8)


# A flat shape on the front, its outline given as (x, z), pulled `d` metres back from y
def slab(outline, y, d, material, back=True):
    n = len(outline)
    verts = [(x, y, z) for x, z in outline] + [(x, y + d, z) for x, z in outline]
    turn = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(outline, outline[1:] + outline[:1])) > 0
    faces = [tuple(range(n)) if turn else tuple(range(n))[::-1]]
    if back:
        faces.append(tuple(range(n, 2 * n))[::-1] if turn else tuple(range(n, 2 * n)))
    for i in range(n):
        j = (i + 1) % n
        faces.append((i, n + i, n + j, j) if turn else (j, n + j, n + i, i))
    solid(verts, faces, material)


# A square bar between two points, open at its ends
def bar(a, b, thick, material):
    a, b = Vector(a), Vector(b)
    way = (b - a).normalized()
    side = way.cross(Vector((0, 0, 1)) if abs(way.z) < 0.9 else Vector((1, 0, 0))).normalized() * thick / 2
    up = side.cross(way).normalized() * thick / 2
    corners = [-side - up, side - up, side + up, -side + up]
    verts = [a + c for c in corners] + [b + c for c in corners]
    solid(verts, [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)], material)


FONT = Path(__file__).resolve().parents[3] / "web" / "fonts" / "display.woff2"


# Flat letters on the front, centred at (x, z), at most `wide` metres long. `turn` faces them another way
def words(text, x, z, size, y, material, wide=None, turn=0.0):
    curve = bpy.data.curves.new("words", "FONT")
    curve.font = bpy.data.fonts.load(str(FONT), check_existing=True)
    curve.body, curve.size, curve.resolution_u = text, size, 2
    curve.align_x, curve.align_y = "CENTER", "CENTER"
    curve.space_line = 0.85
    curve.materials.append(material)
    obj = bpy.data.objects.new("words", curve)
    bpy.context.scene.collection.objects.link(obj)
    bpy.context.view_layer.update()
    squeeze = min(1.0, wide / obj.dimensions.x) if wide else 1.0
    obj.matrix_world = Matrix.Translation((x, y, z)) @ Matrix.Rotation(turn, 4, "Z") @ Matrix.Rotation(math.radians(90), 4, "X") @ Matrix.Scale(squeeze, 4)
