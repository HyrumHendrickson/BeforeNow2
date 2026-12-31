# Before Now 2

A pixel art metroidvania set in a folklore countryside: hedgerows and hill farms, thatched cottages, misty fens, winter fjords under the northern lights, and standing stones that still remember something. You are a small hooded wanderer with a red cloak and a long way to walk.

![The title screen](docs/title.png)

Three journeys can be kept side by side. Each is written down at every fire, in `journey-1.txt` to `journey-3.txt` beside the `levels` folder.

You carry one thing at a time: **pipes** that wake the dead, a **candle** that carries fire, or a **sword**. Campfires are where you change your mind, but all but one are cold, and a candle goes out at the first knock. In each place there is a grave, and in each grave somebody who can teach you to move as they once did.

![Speaking with a ghost](docs/ghost.png)

**Early days.** There are three places, joined in a loop, and a level editor to make more. Enemies, puzzles and sound come next; [TODO.md](TODO.md) has the plan.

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
| Space, Z, W or Up | jump; hold to jump higher; in water, kick upwards |
| Down + jump | drop through a plank |
| X or J | use what you hold: swing, or play |
| E | light, sit by a fire, open your pack while sitting, speak |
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

| In the window | |
| --- | --- |
| Left button | paint, or place a thing |
| Right button | erase |
| Shift + drag | fill a box of tiles |
| Middle button, or Space + drag | move the view (arrows and WASD work too) |
| Wheel | zoom |
| 1 2 3 4 5 | ground, plank, thorn, water, erase |
| G | grid |
| B | meadow, swamp or fjord |
| T | what the ghost here teaches |
| M | the map, where rooms are joined |
| N | rename the level |
| P | play the level right here, and stop |
| Ctrl+Z, Ctrl+Y, Ctrl+S | undo, redo, save |
| Esc | back to the list of levels |

While trying a level out, 1 to 3 change the item and T gives every power.

**Joining rooms.** Give each room a waterfall to arrive by and a well to leave by. On the map, click a well and then the waterfall it should come out of. Right click either to close the passage.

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
