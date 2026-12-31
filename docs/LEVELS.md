# Making levels

A level is one text file in `levels/`. The game and Loom both list whatever is there.

## The file

```
name Mill Pond
biome swamp
size 24 7
at waterfall 2 4 a
at spawn 6 4
at campfire 8 4
at reeds 12 5
at grave 17 4 dash
at item 14 4 pipes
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

- `biome` is `meadow`, `swamp`, `fjord` or `indoors`. Leave it out for a meadow. `size` is width then height, up to 1024 each.
- `at KIND X Y` places a thing. It stands on the bottom edge of its cell, so over a floor at row 5 it goes at row 4.
- Some things end in one more word. A `grave` says whose ghost lies there: `dash`, `leap` (a second jump), `cling`, `swim`, `carry` (a second hand) or `chant` (a second incantation). An `item` says what it is: `pipes`, `candle`, `sword`, `shield`, `boomerang`, `key` or `relic`.
- The same ghost or item may be placed as often as you like, in any rooms. Once a player finds one, the others become lives in that journey: one more heart each.
- Each `well` and each `waterfall` has a letter after its place, as in `at well 9 3 a`. No two in a room share one. Older levels say `door`, which is read as `well`, and name their one ghost on a line of its own, as in `ghost leap`.
- A `cottage`, `hut`, `stavkirke` or `stabbur` may have a letter too, as in `at cottage 21 39 c`. Then it is locked, and leads to a `doorway` in a room of its own.
- After `map` comes one line for each row, one character for each tile:

| Tile | Glyph | |
| --- | --- | --- |
| air | `.` | |
| ground | `#` | solid; grass grows on top by itself |
| plank | `=` | stand on it, jump up through it, drop down through it |
| thorn | `^` | sends the hero back to safe ground |
| water | `~` | one tile deep it slows the hero; deeper, it drowns whoever cannot swim |
| hollow | `:` | the inside of a cave: air, with earth behind it |

Coordinates are tiles from the top left, starting at `0 0`.

Things: `spawn` and `campfire` (one of each), `grave`, `item`, `well` and `waterfall` (up to 26 together), `oak`, `birch`, `bush`, `mushroom`, `fence`, `lantern`, `runestone`, `cottage`, `cypress`, `reeds`, `log`, `hut`, `wisp`, `vent`, `spruce`, `stavkirke`, `stabbur`, `longship`, `cairn`, `troll`, `scarecrow`, `leviathan`, `elder`, `table`, `shelf`, `bed`, `altar`, `doorway` (the way out of a building, with a letter).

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
| `loom rooms` | where every well leads, where every ghost and item is, and what is amiss |
| `loom link ROOM WELL ROOM WATERFALL` | lead a well to a waterfall |
| `loom unlink ROOM WELL` | close a passage |
| `loom render FILE OUT.png [X Y W H] [grid]` | a picture, as the game paints it |

The edits:

| Edit | Does |
| --- | --- |
| `fill TILE X Y [W H]` | a rectangle of tiles |
| `flood TILE X Y` | every joined tile of the kind found there |
| `place KIND X Y [WHICH]` | stands something in a cell |
| `set X Y WHICH` | changes which ghost, item or letter it is |
| `move X Y X2 Y2` | moves a thing |
| `remove X Y` | takes a thing away |
| `clear X Y W H` | takes away every tile and thing in a rectangle |
| `copy X Y W H X2 Y2` | copies a rectangle, tiles and things |
| `name WORDS`, `biome BIOME` | the level's name, and its background |
| `resize W H`, `grow L T R B` | its size, from the top left or at each side |

What makes a room good, and how vents, wisps and huts behave, is in [AGENTS.md](../AGENTS.md#making-levels-as-an-agent).
