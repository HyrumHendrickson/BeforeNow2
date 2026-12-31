# Before Now 2

A pixel art metroidvania set in a folklore countryside: hedgerows and hill farms, thatched cottages, misty fens, winter fjords under the northern lights, and standing stones that still remember something. You are a small hooded wanderer with a red cloak and a long way to walk.

![The title screen](docs/title.png)

Three journeys can be kept side by side. Each is written down at every fire, in `journey-1.txt` to `journey-3.txt` beside the `levels` folder. To be rid of one, press its delete button, or Delete, where you choose a journey.

You set out with nothing. Out there are **pipes** that wake the dead, a **candle** that carries fire, a **sword**, a **shield**, a **boomerang**, a **key** to the houses and a **relic** that heals, and you can hold one of them at a time. Campfires are where you change your mind, but all but one are cold, and a candle goes out at the first knock. Here and there is a grave, and in each grave somebody who can teach you what they once could: to dash, to leap, to climb, to swim, to hold two things at once, or to keep two incantations in mind.

You begin with three hearts. The same ghost or item may wait in several places; find one, and every other becomes another heart. When you fall, you wake at the last fire you sat by.

Not everything out there is friendly. Keep an eye on the scarecrows. And if you must play your pipes to a stone troll, have somewhere to run.

![A troll, awake](docs/troll.png)

The great ones each know a word, and whoever beats them learns it. One is a tree, not far from where you begin. Another is in the fen, under the lake, where the water is too still.

![The leviathan](docs/leviathan.png)

![The elder tree](docs/elder.png)

![Speaking with a ghost](docs/ghost.png)

**Early days.** There are three places, joined in a loop, four houses to look into, a few creatures, and a level editor to make more. More creatures, puzzles and sound come next; [TODO.md](TODO.md) has the plan.

| | |
| --- | --- |
| ![Hollyhock Meadow](docs/meadow.png) | ![Candlewick Fen](docs/fen.png) |

![Trollvik](docs/fjord.png)

## Play

Install [Rust](https://rustup.rs) (1.88 or newer), then, in this folder:

```sh
cargo run --release -p game                       # title, settings, choose a world
cargo run --release -p game -- levels/my.level    # straight into one level
```

Every journey starts in the meadow and goes on down its wells: jump into one, and you fall out of a waterfall somewhere else. There is no going back up. To try one room alone, run `cargo run --release -- levels/fen.level`; nothing is saved then. Settings are kept in `settings.txt` beside the `levels` folder, and in a browser by the browser itself. On a touch screen, buttons appear when you first touch it.

| Keys | |
| --- | --- |
| Arrows, or A and D | walk |
| Space, Z, W or Up | jump; hold to jump higher |
| Down + jump | drop through a plank |
| Jump, Down | in deep water, up and down, once you can swim |
| X or J | use what you hold: swing, play, throw, unlock; keep it down to hold up the shield |
| V or L | the same for your other hand, once you have the use of it |
| E | light, sit by a fire, open your pack while sitting, speak |
| Q, R | say an incantation, and the second, once you know any |
| C, K or Shift | dash, once a ghost has taught you |
| Esc or P | pause |

`web/build.sh` puts the whole game in a single page, `web/index.html`. On Windows, run it from Git Bash.

## Make levels

Loom is one program with two faces: a window for hands, and commands for scripts and agents. Both make exactly the same edits.

```sh
cargo install --path crates/loom     # once, to have `loom` anywhere
loom                                 # pick a level from the list, or start a new one
```

![Loom](docs/loom.png)

The palette on the left holds everything there is to place, sorted into tiles, places, items, ghosts and scenery. The panel on the right shows whatever is selected: which ghost lies in a grave, which item this is and where else it can be found, where a well comes out. Below that are the level's name, background and size, a list of problems to click on, and a small map. F1 shows every key.

| Tool | |
| --- | --- |
| Select (V) | click a thing, or drag a box round some; drag or use the arrows to move it, ctrl + drag to copy it |
| Brush (B) | paint tiles; the right button erases; `[` and `]` change the size |
| Box (R), Fill (F) | a rectangle of tiles, or every joined tile of one kind |
| Pick (I), or Alt + click | go on with whatever you click |

| Keys | |
| --- | --- |
| Ctrl + C, X, V, D | copy, cut, paste, duplicate, also from one room to another |
| T | the next ghost, item or letter for what is selected |
| Ctrl + Z, Y, S | undo, redo, save |
| Wheel, Space + drag, 0 | zoom, move the view, see the whole level |
| G, L, K | the grid; how dark it will be; which ledges need a power |
| P, Shift + P | play from the spawn, or from the pointer |
| M | the map, where rooms are joined |

While trying a level out, 1 to 5 put an item in hand and T gives every power.

**Joining rooms.** Give each room a waterfall to arrive by and a well to leave by. On the map, click a well and then the waterfall it should come out of. Right click either to close the passage. A selected well also lists every waterfall it could lead to.

![The map of rooms](docs/map.png)

Ledges nobody can reach, even with every power, glow red. Loom finds them by playing the real physics from every foothold.

The same things by command:

```sh
loom list                                         # every level there is
loom show levels/meadow.level 0 20 60 14          # the map as text, with rulers
loom do levels/meadow.level fill plank 40 20 5 1  # one edit
loom run levels/meadow.level < edits.txt          # many edits, all or none
loom check levels/meadow.level                    # mistakes, unreachable places, what needs a power
loom rooms                                        # where every well leads
loom do levels/fen.level set 36 21 swim           # change which ghost lies in a grave
loom link meadow b fen a                          # lead a well to a waterfall
loom render levels/meadow.level out.png           # paint it exactly as the game does
loom help
```

Levels are plain text, so they can be read, compared and edited by hand. [docs/LEVELS.md](docs/LEVELS.md) describes the file.

## Where things are

| Crate | What it does | Knows about |
| --- | --- | --- |
| `world` | levels, their file format, edit commands | nothing |
| `sim` | movement, hazards, and the journey: items, fire, hearts, ghosts, powers | `world` |
| `art` | paints every picture, arranges the scene | `world`, `sim` |
| `stage` | textures, input, camera, menus, saving | the above, and the window library |
| `game` | the game | all of it |
| `loom` | the level editor | all of it |

There are no image files. All art is painted by code when the game starts, in well under a second.

## Documents

| | |
| --- | --- |
| [AGENTS.md](AGENTS.md) | the vision, the art direction and the rules of the house |
| [TODO.md](TODO.md) | the road ahead |
| [CONTRIBUTING.md](CONTRIBUTING.md) | how to help, and the [code of conduct](CODE_OF_CONDUCT.md) |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | how the program fits together |
| [docs/LEVELS.md](docs/LEVELS.md) | the level format and the editor's commands |
| [docs/RELEASING.md](docs/RELEASING.md) | how a version goes out |
| [CHANGELOG.md](CHANGELOG.md) | what has changed |
| [SECURITY.md](SECURITY.md) | reporting a problem privately |

## License

All rights reserved. You may read, build and play it; see [LICENSE](LICENSE). [CREDITS.md](CREDITS.md) lists the font and libraries, which keep their own licenses.
