# Before Now 2

A pixel art metroidvania set in a folklore countryside: hedgerows and hill farms, thatched cottages, misty fens, and standing stones that still remember something. You are a small hooded wanderer with a red cloak and a long way to walk.

![The title screen](docs/title.png)

**Early days.** There are two places to explore and a level editor to make more. Combat, abilities, puzzles and sound come next; [TODO.md](TODO.md) has the plan.

| | |
| --- | --- |
| ![Hollyhock Meadow](docs/meadow.png) | ![Candlewick Fen](docs/fen.png) |

## Play

Install [Rust](https://rustup.rs) (1.88 or newer), then, in this folder:

```sh
cargo run --release -p game                       # title, settings, choose a world
cargo run --release -p game -- levels/my.level    # straight into one level
```

Every `.level` file in the `levels` folder appears under **play**. Settings are kept in `settings.txt` beside that folder; in a browser they last until the page closes. On a touch screen, buttons appear when you first touch it.

| Keys | |
| --- | --- |
| Arrows, or A and D | walk |
| Space, Z, W or Up | jump; hold to jump higher; in water, kick upwards |
| Down + jump | drop through a plank |
| R | start again |
| Esc | menu |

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
| B | meadow or swamp |
| N | rename the level |
| P | play the level right here, and stop |
| Ctrl+Z, Ctrl+Y, Ctrl+S | undo, redo, save |
| Esc | back to the list of levels |

Ledges nobody can reach glow red. Loom finds them by playing the real physics from every foothold.

The same things by command:

```sh
loom list                                         # every level there is
loom show levels/meadow.level 0 20 60 14          # the map as text, with rulers
loom do levels/meadow.level fill plank 40 20 5 1  # one edit
loom run levels/meadow.level < edits.txt          # many edits, all or none
loom check levels/meadow.level                    # mistakes and unreachable places
loom render levels/meadow.level out.png           # paint it exactly as the game does
loom help
```

Levels are plain text, so they can be read, compared and edited by hand. [docs/LEVELS.md](docs/LEVELS.md) describes the file.

## Where things are

| Crate | What it does | Knows about |
| --- | --- | --- |
| `world` | levels, their file format, edit commands | nothing |
| `sim` | movement, water, marsh gas, wisps, reachability | `world` |
| `art` | paints every picture, arranges the scene | `world`, `sim` |
| `stage` | textures, input, camera, menus, the level picker | the above, and the window library |
| `game` | the game | all of it |
| `loom` | the level editor | all of it |

There are no image files. All art is painted by code when the game starts, in about a quarter of a second.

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
