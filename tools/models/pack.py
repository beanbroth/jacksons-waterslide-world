# Turns downloaded or scripted models into the game's own format, see docs/models.md. Runs inside Blender
import json
import math
import struct
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

ROOT = Path(__file__).resolve().parents[2]
SLOTS = {"fixed": 0, "A": 1, "B": 2}
# Patterns the shaders draw on a face, mirrored by the facades in src/render/shaders/facade.glsl
FACADES = {"plain": 0, "windows": 1, "glass": 2, "piers": 3, "screen": 4, "bulbs": 5, "brick": 6, "news": 7}
GLOSS = 0.2


def clear():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def load(folder, entry):
    source = folder / (entry.get("file") or entry["script"])
    kind = source.suffix.lower()
    if kind == ".py":
        # Scripts of a set may share a module that lies beside them
        sys.path[:0] = [] if str(folder) in sys.path else [str(folder)]
        exec(compile(source.read_text(encoding="utf-8"), str(source), "exec"), {"bpy": bpy, "entry": entry, "shade": shade})
    elif kind in (".glb", ".gltf"):
        bpy.ops.import_scene.gltf(filepath=str(source))
    elif kind == ".obj":
        bpy.ops.wm.obj_import(filepath=str(source))
    elif kind == ".fbx":
        bpy.ops.import_scene.fbx(filepath=str(source))
    else:
        raise ValueError(f"{source} is not a kind of model this reads")
    bpy.context.view_layer.update()


def pixels(image, cache={}):
    if image.name not in cache:
        cache[image.name] = (image.size[0], image.size[1], image.pixels[:])
    return cache[image.name]


# The colour a material gives a face, as sRGB bytes
def shade(material, uv, cache):
    color, image = (0.8, 0.8, 0.8), None
    if material:
        if material.use_nodes:
            body = next((n for n in material.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if body:
                color = tuple(body.inputs["Base Color"].default_value)[:3]
                if body.inputs["Base Color"].is_linked:
                    image = next((n.image for n in material.node_tree.nodes if n.type == "TEX_IMAGE" and n.image), None)
        else:
            color = tuple(material.diffuse_color)[:3]
    if image and uv:
        wide, high, data = pixels(image, cache)
        x, y = int(uv[0] % 1.0 * wide) % wide, int(uv[1] % 1.0 * high) % high
        at = (y * wide + x) * 4
        color = data[at:at + 3]
    else:
        # The game's shaders square a colour to light it
        color = tuple(math.sqrt(max(c, 0.0)) for c in color)
    return tuple(min(255, max(0, round(c * 255))) for c in color)


def look(entry, material, color):
    blend = entry.get("blend", 1)
    color = tuple(min(255, round(c / blend) * blend) for c in color)
    name, hexed = material.name if material else "", "#%02x%02x%02x" % color
    # A script can set these on its materials
    own = {key: material[key] for key in ("slot", "gloss", "glow", "facade") if material and key in material}
    paint = {**own, **entry.get("paint", {}).get("*", {}), **entry.get("paint", {}).get(name, {}), **entry.get("paint", {}).get(hexed, {})}
    if "color" in paint:
        color = tuple(int(paint["color"][i:i + 2], 16) for i in (1, 3, 5))
    kind = SLOTS[paint.get("slot", "fixed")] + 4 * FACADES[paint.get("facade", "plain")]
    return (*color, kind, round(paint.get("gloss", GLOSS) * 255), round(paint.get("glow", 0) * 255))


# Every mesh in the file as one, in the game's axes, with a face's material as an index into the palette
def gather(entry):
    graph = bpy.context.evaluated_depsgraph_get()
    verts, faces, kinds, palette, cache = [], [], [], [], {}
    turn = Matrix.Rotation(math.radians(entry.get("turn", 0)), 4, "Z") @ Matrix.Rotation(math.radians(entry.get("tilt", 0)), 4, "X")
    for obj in sorted(bpy.context.scene.objects, key=lambda o: o.name):
        if obj.type not in ("MESH", "CURVE", "FONT", "SURFACE", "META"):
            continue
        only, drop = entry.get("only"), entry.get("drop", [])
        if (only and not any(obj.name.startswith(n) for n in only)) or any(obj.name.startswith(n) for n in drop):
            continue
        shape = obj.evaluated_get(graph)
        mesh = shape.to_mesh()
        at, first = turn @ obj.matrix_world, len(verts)
        verts += [at @ v.co for v in mesh.vertices]
        uvs = mesh.uv_layers.active
        mirrored = at.determinant() < 0
        for face in mesh.polygons:
            material = obj.material_slots[face.material_index].material if face.material_index < len(obj.material_slots) else None
            uv = None
            if uvs:
                corners = [uvs.data[i].uv for i in face.loop_indices]
                uv = (sum(c[0] for c in corners) / len(corners), sum(c[1] for c in corners) / len(corners))
            kind = look(entry, material, shade(material, uv, cache))
            if kind not in palette:
                palette.append(kind)
            corners = [first + i for i in face.vertices]
            faces.append(corners[::-1] if mirrored else corners)
            kinds.append(palette.index(kind))
        shape.to_mesh_clear()
    if not faces:
        raise ValueError(f"{entry['name']} has no meshes")
    if len(palette) > 250:
        raise ValueError(f"{entry['name']} has {len(palette)} colours, more than 250. Give it a simpler texture or paint over it")
    return verts, faces, kinds, palette


# Moved to its origin and scaled to size
def fit(entry, verts):
    low = Vector(min(v[i] for v in verts) for i in range(3))
    high = Vector(max(v[i] for v in verts) for i in range(3))
    size = high - low
    scale = entry.get("scale", 1.0)
    if "height" in entry:
        scale = entry["height"] / size.z
    if "length" in entry:
        scale = entry["length"] / max(size.x, size.y)
    origin = entry.get("origin", "base")
    middle = (low + high) / 2
    at = {"base": Vector((middle.x, middle.y, low.z)), "middle": middle, "keep": Vector((0, 0, 0))}[origin]
    return [(v - at) * scale for v in verts]


def tidy(entry, verts, faces, kinds, palette):
    mesh = bpy.data.meshes.new(entry["name"])
    mesh.from_pydata(verts, [], faces)
    for kind in palette:
        material = bpy.data.materials.new("m")
        material.diffuse_color = (*((c / 255) ** 2 for c in kind[:3]), 1)
        mesh.materials.append(material)
    mesh.polygons.foreach_set("material_index", kinds)
    mesh.update()
    obj = bpy.data.objects.new(entry["name"], mesh)
    bpy.context.scene.collection.objects.link(obj)
    bpy.context.view_layer.objects.active = obj
    # Files split vertices at every hard edge. Joined up they can be thinned and shaded again
    weld = obj.modifiers.new("weld", "WELD")
    weld.merge_threshold = 1e-4 * max(obj.dimensions)
    count = sum(len(f) - 2 for f in faces)
    most = entry.get("triangles", 2000)
    if count > most:
        thin = obj.modifiers.new("thin", "DECIMATE")
        thin.ratio = most / count
    obj.modifiers.new("cut", "TRIANGULATE")
    done = bpy.data.meshes.new_from_object(obj.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    done.polygons.foreach_set("use_smooth", [True] * len(done.polygons))
    done.set_sharp_from_angle(angle=math.radians(entry.get("smooth", 35)))
    if entry.get("puffy"):
        # Big faces stay flat and the narrow ones round them bend the light, which also splits fewer vertices
        soft = bpy.data.objects.new(entry["name"], done)
        bpy.context.scene.collection.objects.link(soft)
        weigh = soft.modifiers.new("weigh", "WEIGHTED_NORMAL")
        weigh.keep_sharp, weigh.weight = True, 60
        done = bpy.data.meshes.new_from_object(soft.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    return done, count


def pack(entry, mesh, palette):
    name = entry["name"].encode()
    low = [min(v.co[i] for v in mesh.vertices) for i in range(3)]
    high = [max(v.co[i] for v in mesh.vertices) for i in range(3)]
    # Blender is z up and the game y up
    low, high = (low[0], low[2], -high[1]), (high[0], high[2], -low[1])
    size = [max(h - l, 1e-6) for l, h in zip(low, high)]
    verts, indices, seen = [], [], {}
    normals = mesh.corner_normals
    for face in mesh.polygons:
        corners = [mesh.vertices[v].co for v in face.vertices]
        if (corners[1] - corners[0]).cross(corners[2] - corners[0]).length < 1e-10:
            continue
        for loop in face.loop_indices:
            p, n = mesh.vertices[mesh.loops[loop].vertex_index].co, normals[loop].vector
            place = (p.x, p.z, -p.y)
            at = [round((c - l) / s * 65535) for c, l, s in zip(place, low, size)]
            vertex = (*at, *(round(max(-1, min(1, c)) * 127) for c in (n.x, n.z, -n.y)), face.material_index)
            if vertex not in seen:
                seen[vertex] = len(verts)
                verts.append(vertex)
            indices.append(seen[vertex])
    if len(verts) > 65535:
        raise ValueError(f"{entry['name']} has {len(verts)} vertices. Lower its triangles")
    out = struct.pack("<B", len(name)) + name + struct.pack("<6f", *low, *size)
    out += struct.pack("<BHI", len(palette), len(verts), len(indices))
    out += b"".join(struct.pack("<6B", *kind) for kind in palette)
    out += b"".join(struct.pack("<3H3bB", *v) for v in verts)
    out += struct.pack(f"<{len(indices)}H", *indices)
    return out, len(verts), len(indices) // 3


def sheet(meshes, path):
    clear()
    scene = bpy.context.scene
    across = math.ceil(math.sqrt(len(meshes) * 1.6))
    for i, (name, data) in enumerate(meshes):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(*data[0])
        for color in data[2]:
            material = bpy.data.materials.new("m")
            material.diffuse_color = (*((c / 255) ** 2 for c in color[:3]), 1)
            mesh.materials.append(material)
        mesh.polygons.foreach_set("material_index", data[1])
        mesh.update()
        low = Vector(min(v.co[k] for v in mesh.vertices) for k in range(3))
        high = Vector(max(v.co[k] for v in mesh.vertices) for k in range(3))
        obj = bpy.data.objects.new(name, mesh)
        scale = 1 / max((high - low).length, 1e-6)
        spot = Vector(((i % across) * 1.1, 0, -(i // across) * 1.25))
        # Seen from the front, a little to the side and above
        tilt = Matrix.Rotation(math.radians(22), 4, "X") @ Matrix.Rotation(math.radians(-32), 4, "Z")
        obj.matrix_world = Matrix.Translation(spot) @ Matrix.Scale(scale, 4) @ tilt @ Matrix.Translation(-(low + high) / 2)
        scene.collection.objects.link(obj)
        words = bpy.data.curves.new(name, "FONT")
        words.body, words.size, words.align_x = name, 0.1, "CENTER"
        label = bpy.data.objects.new(name + " label", words)
        label.matrix_world = Matrix.Translation(spot + Vector((0, -1, -0.62))) @ Matrix.Rotation(math.radians(90), 4, "X")
        scene.collection.objects.link(label)
    rows = math.ceil(len(meshes) / across)
    camera = bpy.data.objects.new("eye", bpy.data.cameras.new("eye"))
    camera.data.type, camera.data.ortho_scale = "ORTHO", max(across * 1.1, rows * 1.25)
    camera.matrix_world = Matrix.Translation(((across - 1) * 0.55, -20, -(rows - 1) * 0.625)) @ Matrix.Rotation(math.radians(90), 4, "X")
    scene.collection.objects.link(camera)
    scene.camera = camera
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.color_type, scene.display.shading.light = "MATERIAL", "STUDIO"
    scene.display.shading.show_cavity = True
    scene.view_settings.view_transform = "Standard"
    wide = across * 1.1 >= rows * 1.25
    big = 1600
    scene.render.resolution_x = big if wide else round(big * across * 1.1 / (rows * 1.25))
    scene.render.resolution_y = round(big * rows * 1.25 / (across * 1.1)) if wide else big
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def main():
    sys.stdout.reconfigure(line_buffering=True)
    name = sys.argv[sys.argv.index("--") + 1]
    folder = ROOT / "art" / "models" / name
    entries = json.loads((folder / "recipe.json").read_text(encoding="utf-8"))
    out, pictures = [], []
    for entry in entries:
        clear()
        load(folder, entry)
        verts, faces, kinds, palette = gather(entry)
        mesh, before = tidy(entry, fit(entry, verts), faces, kinds, palette)
        data, points, triangles = pack(entry, mesh, palette)
        out.append(data)
        used = {}
        for face in mesh.polygons:
            used[face.material_index] = used.get(face.material_index, 0) + 1
        size = [max(v.co[i] for v in mesh.vertices) - min(v.co[i] for v in mesh.vertices) for i in range(3)]
        colors = " ".join("#%02x%02x%02x:%d" % (*palette[k][:3], n) for k, n in sorted(used.items(), key=lambda u: -u[1])[:12])
        print(f"{entry['name']}: {size[0]:.1f} x {size[2]:.1f} x {size[1]:.1f} m, {before} to {triangles} triangles, {points} vertices, {len(data) / 1024:.1f} KB  {colors}")
        shape = ([tuple(v.co) for v in mesh.vertices], [], [tuple(p.vertices) for p in mesh.polygons])
        pictures.append((entry["name"], (shape, [p.material_index for p in mesh.polygons], palette)))
    data = b"JWP1" + struct.pack("<I", len(out)) + b"".join(out)
    (ROOT / "web" / "models" / f"{name}.bin").write_bytes(data)
    sheet(pictures, ROOT / "shots" / f"{name}.png")
    print(f"web/models/{name}.bin has {len(out)} models in {len(data) / 1024:.0f} KB. See them in shots/{name}.png")


main()
