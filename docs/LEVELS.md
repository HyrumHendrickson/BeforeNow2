# Making levels

A level is one text file in `levels/`. The game and Loom both list whatever is there.

## The file

```
name Mill Pond
biome swamp
size 24 7
ghost dash
at waterfall 2 4 a
at spawn 6 4
at campfire 8 4
at reeds 12 5
at grave 17 4
at well 21 4 b
map
........................
........................
..........====..........
........................
........................
##########~~~~##########
########################
```

- `biome` is `meadow`, `swamp` or `fjord`. Leave it out for a meadow. `size` is width then height, up to 1024 each.
- `at KIND X Y` places a thing. It stands on the bottom edge of its cell, so over a floor at row 5 it goes at row 4.
- `ghost POWER` says what the ghost in this level's grave gives: `dash`, `leap` (a second jump) or `cling`.
- Each `well` and each `waterfall` has a letter after its place, as in `at well 9 3 a`. No two in a room share one. Older levels say `door`, which is read as `well`.
- After `map` comes one line for each row, one character for each tile:

| Tile | Glyph | |
| --- | --- | --- |
| air | `.` | |
| ground | `#` | solid; grass grows on top by itself |
| plank | `=` | stand on it, jump up through it, drop down through it |
| thorn | `^` | sends the hero back to safe ground |
| water | `~` | slows the hero |

Coordinates are tiles from the top left, starting at `0 0`.

Things: `spawn`, `campfire` and `grave` (one of each), `well` and `waterfall` (up to 26 together), `oak`, `birch`, `bush`, `mushroom`, `fence`, `lantern`, `runestone`, `cottage`, `cypress`, `reeds`, `log`, `hut`, `wisp`, `vent`, `spruce`, `stavkirke`, `stabbur`, `longship`, `cairn`, `troll`.

## How rooms join

`levels/world.links` says which well comes out of which waterfall. Passages go one way, and rooms go by their file's name:

```
meadow b > fen a
fen b > fjord a
```

Click a well and then a waterfall on the map in Loom (press M), or use `loom link`, `loom unlink` and `loom rooms`.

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
| `loom check FILE` | mistakes, places nobody can reach, and which ledges need a power |
| `loom rooms` | where every well leads, and what is amiss |
| `loom link ROOM WELL ROOM WATERFALL` | lead a well to a waterfall |
| `loom unlink ROOM WELL` | close a passage |
| `loom render FILE OUT.png [X Y W H] [grid]` | a picture, as the game paints it |

Edits are `fill TILE X Y [W H]`, `place KIND X Y`, `remove X Y`, `name WORDS`, `biome BIOME`, `ghost POWER` and `resize W H`.

What makes a room good, and how vents, wisps and huts behave, is in [AGENTS.md](../AGENTS.md#making-levels-as-an-agent).
