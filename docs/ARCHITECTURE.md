# Architecture

How the program fits together. For why it is this way, see the code rules in [AGENTS.md](../AGENTS.md).

## Crates

```mermaid
flowchart LR
  world --> sim --> art --> stage
  stage --> game
  stage --> loom
```

An arrow means "is used by". Nothing points back.

| Crate | Start reading at | Holds |
| --- | --- | --- |
| `world` | `level.rs`, `cmd.rs` | The grid, things and biomes; the text format; every edit as a `Cmd` |
| `sim` | `hero.rs`, `tune.rs` | One fixed step of movement; marsh gas; wisps; `reach.rs`, which finds what can be reached |
| `art` | `scene/mod.rs`, `palette.rs` | Painters for every picture, and the list of blits that makes a frame |
| `stage` | `screen.rs`, `play.rs` | Textures, input, camera, menus, the level picker, finding levels |
| `game` | `app.rs` | Title, settings, worlds, playing, paused |
| `loom` | `cli.rs`, `window/mod.rs` | The editor's commands and its window |

## One frame

1. `stage::Play` turns real time into fixed steps of 1/120 second and calls `Hero::step` for each. It keeps the last two states, so drawing between steps is smooth.
2. `art::scene::compose` takes the level, the time, the view and the cast, and returns a flat list of blits, back to front.
3. `stage::Screen` draws that list to a small canvas, then enlarges it by a whole number.

`art::soft::render` can take the same list and draw it to memory. That is how `loom render` works with no window, and why its pictures match the game.

## Decisions worth knowing

- **Art is code.** Pictures are painted once at start-up from ramps and noise. The same place always looks the same, because noise depends only on position.
- **Terrain is painted in chunks** of 256 pixels. An edit repaints only the chunks it can affect; a test proves the result matches a full repaint.
- **Hazards follow the hero's clock,** not the wall clock. Pausing stops them, and the same inputs always give the same run.
- **Reachability is played, not calculated.** `sim::Reach` tries many jumps from every foothold with the real physics, so it stays right when `tune.rs` changes.

## Adding things

| To add | Touch |
| --- | --- |
| A prop | `world/kinds.rs`; a painter in `art`; `art/sheet.rs` |
| A tile | `world/kinds.rs`; `art/ground.rs` or `art/scene`; `sim/body.rs`; `loom/window/palette.rs` |
| A biome | `world/kinds.rs`; `art/theme.rs`; a backdrop file and `art/scene/backdrop.rs` |
| An editor feature | a `world::Cmd` first, then a key or button |

The compiler points out most of what is missing, because every list of kinds is matched in full.
