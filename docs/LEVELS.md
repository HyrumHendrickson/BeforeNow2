# Making levels

A level is one text file in `levels/`. The game and Loom both list whatever is there.

## The file

```
name Mill Pond
biome swamp
size 12 6
at spawn 1 3
at reeds 7 4
map
............
............
......===...
............
####~~~~####
############
```

- `biome` is `meadow` or `swamp`. Leave it out for a meadow. `size` is width then height, up to 1024 each.
- `at KIND X Y` places a thing. It stands on the bottom edge of its cell, so over a floor at row 4 it goes at row 3.
- After `map` comes one line for each row, one character for each tile:

| Tile | Glyph | |
| --- | --- | --- |
| air | `.` | |
| ground | `#` | solid; grass grows on top by itself |
| plank | `=` | stand on it, jump up through it, drop down through it |
| thorn | `^` | sends the hero back to safe ground |
| water | `~` | slows the hero |

Coordinates are tiles from the top left, starting at `0 0`.

Things: `spawn` (exactly one), `oak`, `birch`, `bush`, `mushroom`, `fence`, `lantern`, `runestone`, `cottage`, `cypress`, `reeds`, `log`, `hut`, `wisp`, `vent`.

## Loom

Run `cargo run --release -p loom` to choose a level and edit it by hand. The [README](../README.md#make-levels) lists the keys.

The same program takes commands. `loom help` prints them all.

| Command | Does |
| --- | --- |
| `loom list` | every level |
| `loom new FILE W H [NAME]` | an empty level |
| `loom show FILE [X Y W H]` | the map with rulers |
| `loom do FILE EDIT` | one edit |
| `loom run FILE < SCRIPT` | many edits, all or none |
| `loom check FILE` | mistakes, and places nobody can reach |
| `loom render FILE OUT.png [X Y W H] [grid]` | a picture, as the game paints it |

Edits are `fill TILE X Y [W H]`, `place KIND X Y`, `remove X Y`, `name WORDS`, `biome BIOME` and `resize W H`.

What makes a room good, and how vents, wisps and huts behave, is in [AGENTS.md](../AGENTS.md#making-levels-as-an-agent).
