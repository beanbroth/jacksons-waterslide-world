# Solids for the scripts here. Blender's axes: z up, the front of a building faces -y
import math
import bpy
from mathutils import Vector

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
