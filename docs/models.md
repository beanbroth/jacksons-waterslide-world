# Models

People, clothes and the slide are built in code. Everything else worth looking at comes from a pack: models other people
made and gave away, or ones made in Blender when nothing fits.

```
art/models/<set>/recipe.json + the source files  ->  bash tools/pack.sh <set>  ->  web/models/<set>.bin, shots/<set>.png
```

1. Find it. Kenney (kenney.nl), Quaternius (quaternius.com), KayKit and Poly Pizza (poly.pizza) are the places to look.
   Only **CC0** or **CC BY** files, never a rip from a game or a file whose licence is unclear. Copy the few files used, not
   the whole kit, to `art/models/<set>/`, and credit each author, licence and page in `CREDITS.md`.
2. Add it to `recipe.json`, a list with one entry a model:

| Key | What |
|---|---|
| `name` | What Rust asks for: `library.get("taxi")`. Unique over all sets |
| `file` or `script` | A `.glb`, `.gltf`, `.obj` or `.fbx`, or a `.py` that builds it with `bpy` (z up, facing -y) |
| `only`, `drop` | Object names to keep or leave out, by how they start |
| `height`, `length` or `scale` | Its size in metres. `length` is the longer level side |
| `origin` | `base` (default), `middle` or `keep` |
| `turn` | Degrees about the up axis, so that it faces +z in the game |
| `tilt` | Degrees about the sideways axis before that, for a model that lies down |
| `triangles` | The most it may have, 2000 unless set. Thinned by Blender |
| `smooth` | Edges sharper than this many degrees stay hard, 35 unless set |
| `puffy` | `true` for a model with bevels: its big faces stay flat and its bevels round. Set `smooth` to 60 with it |
| `paint` | By material name, by `#rrggbb` as the tool prints it, or `*` for all: `color`, `slot` (`A` or `B` takes a tint in the game), `gloss` 0 to 1, `glow` 0 to 1, `facade` for a pattern the shaders draw on a wall, one of `FACADES` in `pack.py` |
| `blend` | Rounds colours to steps of this many, 1 unless set. 24 halves the size of a model with a shaded texture |

A script can set `slot`, `gloss`, `glow` and `facade` on its materials as custom properties instead of `paint`.

3. Run the tool and look at the sheet it draws in `shots/`. Textures become flat colours, one a face.
4. A new set goes in `PACKS` in `web/js/models.js`.
5. What a part is made of (brick, wood, plastic with studs on top and so on) follows from its name, colour and `facade`: see
   `Stuff::of` in `src/render/stuff.rs`. A model that comes out in the wrong one goes in a list there. The textures are
   drawn at start-up by `src/render/shaders/tiles.frag`, so there is nothing to download.

**Budget**: all packs together stay under 900 KB. A model that repeats has under 800 triangles, a landmark under 3,000. The
renderer makes its own rough copy for far off.
