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
| `sim` | `journey.rs`, `hero.rs`, `tune.rs` | The rules of items, fire, hearts and ghosts; one fixed step of movement; marsh gas; wisps; `reach.rs`, which finds what can be reached |
| `art` | `scene/mod.rs`, `palette.rs` | Painters for every picture, and the list of blits that makes a frame |
| `stage` | `screen.rs`, `play.rs` | Textures, input, camera, menus, finding levels, and keeping text (`store.rs`, whose other half for browsers is in `web/shell.html`) |
| `game` | `app.rs`, `app/camp.rs` | Title, settings, the kept journeys, playing, paused, the fireside, talking with ghosts |
| `loom` | `cli.rs`, `window/mod.rs` | The editor's commands and its window |

## One frame

1. `stage::Play` turns real time into fixed steps of 1/120 second and calls `Journey::step` for each. That moves the hero and returns events, such as a well jumped into, for the game to answer. It keeps the last two states, so drawing between steps is smooth.
2. `art::scene::compose` takes the level, the time, the view and the cast, and returns a `Frame`: a flat list of blits, back to front, and in dark countries the shade to lay over them.
3. `stage::Screen` draws that list to a small canvas, then enlarges it by a whole number.

`art::soft::render` can take the same list and draw it to memory. That is how `loom render` works with no window, and why its pictures match the game.

## Decisions worth knowing

- **Art is code.** Pictures are painted once at start-up from ramps and noise. The same place always looks the same, because noise depends only on position.
- **Terrain is painted in chunks** of 256 pixels. An edit repaints only the chunks it can affect; a test proves the result matches a full repaint.
- **A `Journey` is everything the player carries** between rooms. It knows nothing of screens or keys, so tests can play the whole game.
- **Passages live in one file,** `levels/world.links`, not in the levels. They go one way, from a well to a waterfall or through a door (a door has one line for each way), so `loom rooms` checks that every room can be left again.
- **One deed at a time.** Swinging, playing, sitting, stooping, taking a ghost in and travelling by water share one field and one clock in `Journey`. `art::hero` turns it into a pose.
- **Hazards follow the hero's clock,** not the wall clock. Pausing stops them, and the same inputs always give the same run.
- **Finds are unique in a journey.** `Journey::stands` says whether a thing on the map is still itself, has become a life because the hero has one already, or is gone. The scene and the rules both ask it, and nothing else needs to know.
- **Every blow is told the same way.** `Foe` goes from `Wind` to `Strike` to `Spent`, whoever it is. The rules ask only where a blow lands, and the pictures only how far through it is, so neither knows the other. Where the troll's hand is comes from one function that both use.
- **Harm has a place.** Whatever hurts gives the point it comes from, and the hero decides whether a shield is in the way.
- **Reachability is played, not calculated.** `sim::Reach` tries many jumps from every foothold with the real physics, so it stays right when `tune.rs` changes. It remembers every way it found, which is how `loom check` spots pits with no way out.

- **Light is one list.** Whatever shines adds itself to the scene's lights, and `scene/light.rs` turns them into one shade for the frame. It is worked out in memory and not on the graphics card, so the window and `loom render` still match.

## Adding things

| To add | Touch |
| --- | --- |
| A prop | `world/kinds.rs`; a painter in `art`; `art/sheet.rs` |
| A light or a fire | call `shine` or `light` where it is drawn; dark countries need nothing more |
| A dark country | `dark` in its `Theme` |
| Something the hero does | a `Deed` in `sim/journey/deeds.rs`; its pose in `art/hero/deeds.rs`, or `art/hero/arms.rs` if the legs stay free |
| An item | `world/item.rs`; a sign in `art/gear.rs`; `use_item` in `sim/journey/deeds.rs`; its words in `game/app/camp.rs` |
| A creature | `world/kinds.rs`; a `Breed` in `sim/foe/breed.rs` and a file beside it for how it chooses its blows; a sheet in `art`, drawn by `art/scene/foes.rs`; `loom/window/palette.rs` |
| An incantation | `world/spell.rs`; a sign in `art/gear.rs`; what it takes and does in `sim/journey/spells.rs`; its words in `game/app/camp.rs`; whoever teaches it in `sim/foe/breed.rs` |
| A ghost | `world/power.rs`; a robe and a form in `art/ghost.rs`; what it gives in `sim/hero/gifts.rs`; its words in `game/app/camp.rs` |
| A tile | `world/kinds.rs`; `art/ground.rs`, `art/cave.rs` or `art/scene`; `sim/body.rs`; `loom/window/palette.rs` |
| A biome | `world/kinds.rs`; `art/theme.rs`; a backdrop file and `art/scene/backdrop.rs` |
| An editor feature | a `world::Cmd` first, then a key or button |

The compiler points out most of what is missing, because every list of kinds is matched in full.
