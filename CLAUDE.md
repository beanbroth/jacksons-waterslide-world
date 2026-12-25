# CLAUDE.md

**NEVER modify this file unless asked to.**

Jackson's Waterslide World: a waterslide racing game in the browser. **Rust** compiled to WebAssembly, drawing with
raw **WebGL2** through `web-sys`, with menus and HUD in plain HTML, CSS and ES modules. No engine, no bundler, no npm
packages. `docs/brief.md` is what the game is; `docs/architecture.md` says where code goes.

## Ownership

You own the code. Act like you fully own it: you are responsible for this whole codebase, not just the task in front of you. Fix what you find broken instead of working around it, clean up what you touch, and make the calls an owner would make instead of handing them back to the user.

## File Structure

**One file, one job.** A focused file means a change reads only the code it touches, and a file's name says where to
look before anything is searched.

- **File length follows the job.** A file past about 600 lines is usually two jobs: split it on a seam, as its own
  commit.
- **Split on a seam, not a count.** A split that needs an eight-argument function or a leftover file too small to be a
  job is the wrong seam.
- **New code goes where its job lives**, not into whichever file is open. A new responsibility gets a new file.

## Code Style

- **No comments**: only a gotcha stays, one brief `//` line: engine or browser behaviour the code can't show, an order,
  units or precision trap, or a coupling that breaks silently elsewhere (a Rust enum mirrored in JS). No doc comments,
  tuning notes, narration, banners, history or commented-out code.
- **Per-frame code never panics and never allocates**: no `unwrap`, no unchecked index, no `Vec` growth once warm.
  Reuse buffers. Startup code fails loud with a message naming what was missing.
- **Tuning constants** are named `const`s at the top of the file with round human values (0.45, 1.2, 15), never 0.999
  or 137.5.
- **No small helpers** unless reused. **No speculative API**: no fields, options or flags for later. **No backwards
  compatibility**: delete the old path fully, rename freely.
- **Dead code**: remove it on sight and trace transitively.
- **Simple data**: arrays and `Vec` over maps for short collections; plain structs, no trait objects, no ECS. Enums
  append new values at the end and have no `None`.
- **Springs, not lerps.** Anything that chases a moving target uses `Spring` (`src/core/spring.rs`, `web/js/feel.js`):
  cameras, limbs, UI, bars. Chasing a moving target with a lerp is a bug.
- **Absolutely no em-dashes (U+2014) whatsoever**: not in code, comments, strings, docs, commit messages or chat
  replies. Use a hyphen.

## Performance

The target is a cheap phone or an old school laptop at 60 fps.

- **Budget**: under 100 draw calls and 120k triangles a frame, one forward pass and one small shadow map, no
  full-screen post pass. Everything repeated is instanced.
- **Download**: the whole game stays under 3 MB, the wasm under 1 MB. Models are built in code, not downloaded.
- **Quality adapts**: render scale, then shadows, then particles drop when frames run long. The game never looks at the
  device's name.

## Running

- **Check a change**: `bash tools/check.sh` compiles for wasm and prints `OK` or the errors.
- **Build**: `bash tools/build.sh` writes `web/pkg/`. `node tools/serve.mjs` serves `web/` on port 8080 (`PORT` to
  change it).
- **See it**: `node tools/shot.mjs` plays the game in a headless browser and saves screenshots to `shots/`. It never
  opens a window. Run it with no arguments for its options.
- Pushing to `main` deploys through `.github/workflows/deploy.yml`.

## Assets

- **No synthesized sounds**: every clip is a recording from a library, credited in `CREDITS.md`. A sound with no
  recording to hand is left silent and flagged, not faked.
- Characters follow the blocky toy style in the brief. No Roblox logos, names, faces or downloaded Roblox assets.

## Git

- Conventional Commits (`feat:`, `fix:`, `chore:`, `docs:`, `perf:`) with a minimal message: one short lowercase
  imperative line naming what changed, no trailing period.
- **NEVER** add a Co-Authored-By line or any Claude attribution.
- Before committing: `tools/check.sh` is clean and the browser console has no errors.

## End of a Session

- Delete what the session left behind: test logs, scratch files and captures nobody will look at again.
