import math
colors = [(0.95, 0.05, 0.05, 1), (1, 1, 1, 1), (0.02, 0.2, 0.9, 1), (1, 0.6, 0.02, 1)]
bpy.ops.mesh.primitive_uv_sphere_add(segments=24, ring_count=12, radius=1)
ball = bpy.context.object
for color in colors:
    m = bpy.data.materials.new("panel")
    m.use_nodes = True
    m.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = color
    ball.data.materials.append(m)
for face in ball.data.polygons:
    turn = math.atan2(face.center.y, face.center.x) / math.tau + 0.5
    face.material_index = 1 if abs(face.center.z) > 0.93 else int(turn * 8) % 4
