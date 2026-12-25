# Architecture

Rust owns the game and draws it. The page owns menus, HUD and sound, and learns what happened from events.

```
web/js/main.js  -> bridge.js -> App (src/lib.rs) -> Game (src/game.rs) -> systems -> Queue -> Renderer
                   events.js <- floats in wasm memory <- Events (src/events.rs)
```

A frame: `Game::step` moves everything and returns the `View`; `Game::draw` fills the `Queue`; `Renderer::draw` draws
it; `bridge.js` copies `Hud` out and passes the events on.

| Where | What |
|---|---|
| `src/core/` | Springs, random numbers, colours, small maths |
| `src/course/` | The slide as data: `Frame` is one slice across it, `Lane` a run of frames with no forks, `Course` the lanes joined up. `generate.rs` makes a level, `mesh.rs` its geometry. `stream.rs` runs the water down it: `Lane::stream` is where it is, `Lane::wet` whether a spot is in it. `water.rs` is its mesh, on the slide's own cross sections |
| `src/sim/` | Riders on the slide, the crowd's brains, the chase camera |
| `src/character/` | `rig.rs` the six-part body, `puppet.rs` how it moves, `wardrobe/` what it wears |
| `src/props/` | Stars and smash stacks |
| `src/fx/` | Particles, screen shake, hit stops |
| `src/world/` | Themes, one file a world in `places/`, the lagoon, the title stage. A `Thing` is built and moved in code, a `Piece` is a model from a pack |
| `src/render/` | WebGL2: `mesh.rs` builds models, `queue.rs` is what to draw, `shaders/` |
| `web/js/` | One file a screen or service, `events.js` to listen to the game |
| `tools/art.mjs`, `tools/worlds.mjs` | Draw the logo, the icons and the level pictures in `web/art/` |

## Conventions

- Metres, seconds, radians, y up. The slide starts heading towards -z. The sea is at y = 0.
- `Spot { lane, s, x }` places anything on the slide: `s` metres along the lane, `x` metres right of its centre.
  `Course::advance` carries a spot over joins and forks. Course distance (`Course::distance`) is comparable between
  branches; `s` is not.
- A character faces +z in its own space, so its right hand is at -x. Part models are in studs, centred on the part.
- Models come from the packs in `web/models` through `Library::get` (see `models.md`) or are built once at startup with
  `Builder`. Both are drawn by pushing instances. An instance has two tints; a
  vertex says which one it takes, or neither.
- Colours are sRGB bytes. The shaders square them to light in linear space and take the root at the end.
- `Fx` is passed to every system: particles, shake, hit stops, `say(Event)`.
- Enums mirrored in JS say so in a comment. Change both sides together.
