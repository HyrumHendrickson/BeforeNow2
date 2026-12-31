# Working on Before Now 2

For anyone who changes this project, human or agent. Read this first, then take the next open step in [TODO.md](TODO.md). [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) shows where things live.

## Vision

A metroidvania about walking through a countryside that is older and stranger than it looks. The surface is cosy: bees, thatch, lantern light, washing on the line. Underneath is folklore: things that live in wells, bargains made at crossroads, stones that move when nobody counts them. It should feel like a story told by someone who loves the place.

**The player should want to stop and look, and then want to run.**

### Pillars, in order

When two pull against each other, the higher one wins.

1. **Beauty.** Any screenshot, at any moment, could be hung on a wall.
2. **Movement.** Walking across an empty field is already fun.
3. **Discovery.** Every screen holds a question. Every answer opens a path.
4. **Action.** Fights are short, readable and thrilling.
5. **Lightness.** Small code, small download, instant start.

### What we learn from others

We study how these work. We never copy their characters, art, names, music or maps.

| Game | The lesson |
| --- | --- |
| Hollow Knight | A world that trusts you to get lost. Few verbs, each perfect. Enemies that telegraph honestly. |
| Ori | Movement as joy. Backgrounds that breathe. The world reacts to you passing through. |
| Zelda | A tool is a question asked many ways. Teach, test, twist, then combine. |
| Maskborne | A strong mood held in every frame. Abilities that come from creatures you befriend or make. |

## Art direction

Art is the first priority. A feature with placeholder art is not finished.

**Setting.** Late afternoon in early summer. Hedges, wheat, wildflowers, moss, thatch, drystone, birch and oak. Later regions change the hour, season and weather, never the tenderness.

**Resolution.** Tiles are 16 pixels and the view is about 640 x 360, scaled by whole numbers only. The hero is about 36 pixels tall. One art pixel is always one game pixel: never scale, rotate or blur a sprite.

**Colour**
- Every colour comes from a ramp in `crates/art/src/palette.rs`. Add a ramp there before using a new colour.
- Shadows lean blue and violet, light leans gold. Never shade with black or grey.
- Green belongs to the world. **Warm red belongs to the hero**, so the eye always finds them. Nothing large may be red.
- Further away means paler and closer to `HAZE`. The playfield has the strongest contrast on screen.

**Each country has one mood.** Its colours live in a `Theme` (`crates/art/src/theme.rs`) and its backdrop in one file.

| Country | Hour and air | Shadows / light | Its small lights |
| --- | --- | --- | --- |
| Meadow | late afternoon, clear | blue-violet / gold | butterflies, pollen |
| Swamp | deep night behind mist, truly dark | blue-green / whatever the player brings | fireflies, and pale mint for anything uncanny |
| Fjord | clear winter night | indigo / the green of the northern lights | warm windows, falling snow |
| Indoors | any, behind shutters | brown / whatever burns | hearth, lamps, the light at the door |

**Light** comes from the upper left, always.

**The dark** belongs to a `Theme`, not to a room. Where `dark` is set, only what is near a light can be seen well:
- The hero always has a small halo. A lit candle shines much further, and that is what it is for.
- Everything that glows or burns pushes the dark back, through `shine` or `light` in `crates/art/src/scene/light.rs`. A new lamp or fire calls one of them, wherever it is first meant to stand.
- Ledges stay faintly visible, and whatever can hurt is lit before it hurts.

**Form**
- Big readable shape first, then clumps, then single pixels. Detail gathers at edges and rests in the middle.
- Nothing may visibly repeat. Paint from world position, not tile index.
- Dithering is for sky and haze, and even there it should be hard to notice.

**Motion.** Something is always gently moving: grass, pollen, smoke, butterflies, cloth. The world leans away as the hero passes.

**Judging art.** Look at it; never trust the code. Run `loom render` or `loom sprites`, open the picture, and ask:
1. Does it read as itself at real size, in one second?
2. Can you find the hero, the floor and the danger at once?
3. Is it lit from the upper left, in palette?
4. Is there an ugly spot, a seam, a flat edge, a pattern? Fix it before moving on.

## Movement

All the numbers live in `crates/sim/src/tune.rs`. Change feel there and nowhere else.

- Input answers on the same step. Nothing about movement waits for an animation.
- Forgive the player: late jumps, early jumps, clipped corners. Hurt boxes are smaller than they look.
- A full jump rises just over five tiles and crosses about seven.
- Hazards warn before they hurt. Marsh gas bubbles and glows for a second and a half before it burns.
- Deep water drowns whoever cannot swim: they have a second to see it coming, lose a heart, and wake on the bank. One tile of water is only waded through. Never make deep water the only way before the swimming ghost can be had.
- New abilities must change how old rooms are crossed, not only open doors.

## What the player carries

The rules live in `crates/sim/src/journey.rs` and the files beside it, with tests that play them.

- Everyone sets out with nothing. Items are found, kept in the pack, and changed only while sitting at a lit fire.
- One item at a time, until a ghost lends a second hand. The choice should always cost something: with the pipes you cannot fight, with the sword you cannot see.
- A find is unique in a journey, not in the world. The same item or ghost may be placed in many rooms; once one is found, every other copy becomes a life, one more heart for good (`Journey::stands` says what is there now). So a second copy is never wasted: place it where it is worth the climb.
- The shield stops harm from ahead only. Anything that hurts must say where it comes from, as `body::thorns` and `gas::fires` do, so that the shield works against it without knowing what it is.
- Powers have no signs on the screen. The player knows them by using them.
- Everyone starts with three hearts (`tune::HEARTS`). Only lives add to them.
- Fire is hope, and stays lit. Sitting by one heals, saves, and makes it the fire where the fallen wake, still seated. Lighting one does none of this: the player has to sit down.
- Harm puts the candle out. Never put it out for a reason the player could not see coming.
- The key opens a building for good; it need not be carried after that.
- Incantations are to the mind what items are to the hands: known for good, one ready at a time (two, once a ghost makes room), changed only by a fire. Each is learned from something great that was beaten, and each costs something: the flame, a heart (never the last), or nerve. One that is never said, like ripening, works for as long as it is kept ready.
- A heart is three berries. What heals other than a fire goes through `Journey::grow`, so the next lost heart can be seen growing: each berry green, then red. A cut with ripening is half a berry (`tune::RIPE`); the relic grows them steadily. What has grown is never lost to harm.
- Ghosts are persons, not pick-ups. The player may always say no.
- A swing is thrown with the whole body. What the hero does with an item is painted as one figure in `crates/art/src/hero/`, never as an item moving over a still hero.
- Whatever takes a moment is a `Deed` (`crates/sim/src/journey/deeds.rs`): one at a time, on one clock, with a pose of its own. Everything the hero does should be seen being done, so a new action needs a new deed, not a new timer.
- A ghost has no face, only two faint lights. It is painted with the wanderer's clean outline and flat steps of colour; soft shading and grit look foreign here.
- What must outlast the evening goes through `sim::Saved`. A new field in `Journey` that matters to the player needs a line there, and older files must still open.
- Never take control away: moving breaks off any deed. Only the moment inside a well or a waterfall, or in a troll's fist, is out of the player's hands.

## Creatures

The rules live in `crates/sim/src/foe.rs` and the files beside it. Where creatures and the hero meet is `journey/fight.rs`, with tests that play whole fights.

- A creature is placed in a level like anything else, and keeps to the level ground it stands on.
- Every blow has three parts: `Wind`, `Strike`, `Spent`. The wind-up is announced by a pose readable in silhouette, before it can hurt. While spent, the creature is open to an answer. A new attack is a new `Blow`, not a new state.
- Each breed asks one question that no other does. The scarecrow: can you keep an eye on it? The troll: can you wait for your moment? The elder tree: can you stand your ground, and still watch it?
- A blow from a creature throws the hero back; only the place itself sets them on safe ground. A shield stops blows from ahead, but never an open hand.
- Sitting by a fire puts every creature in the room back in its place, whole. The great ones too, unless they are beaten.
- What a great creature teaches is `Breed::teaches`. What else changes when one falls should be something the player can see: the leviathan's end puts out the fires in the fen.
- Something large is made of several `Foe`s with one home, and one of them conducts (`foe/leviathan.rs`). Long limbs are strung from round segments along a curve, never from a turned picture.
- Great creatures (`Breed::great`) sleep until music wakes them. Once woken they stay awake, so that whoever woke one with the pipes can go and fetch a sword. Beaten, they stay beaten, and leave a life.
- Never put a creature where a ghost is spoken with, or on the only way past before there is anything to fight it with, unless it can be outrun.

## Combat and puzzles

- Hits have weight: a brief freeze, a spark, a push. Never screen clutter.
- A puzzle uses things the player already understands. If it needs text, redesign it.
- Teach each idea safely, test it, twist it, then mix it with an older one.

## Code

- **Small files.** One idea each. Aim for under 150 lines; at 250, split.
- **General before particular.** Build a feature so that any room can use it, and avoid code that serves only one room or country. What differs between countries is a value in its `Theme`; what differs between rooms is a tile, a thing or a line in the level file. Before writing `if biome == ...`, or naming a room in code, ask what the general idea is and give it a name. Where a special case truly cannot be avoided, keep it in one place and say why.
- **Few dependencies.** Today: `macroquad` for the window and `png` for the editor. Adding one needs a reason written in the commit.
- **One direction.** `world` <- `sim` <- `art` <- `stage` <- `game`, `loom`. Only `stage`, `game` and `loom` may touch the window library.
- **Pure core.** `world`, `sim` and `art` never read a clock, a file or a random source. Time and seeds are passed in. This is what makes headless tools and tests possible.
- **One edit language.** Every change to a level is a `world::Cmd`. A new editor feature is a new command first and a button second.
- **Plain words** for names. Comments say why, not what.
- No `unsafe`, no warnings, no dead code, no commented-out code.

## Making levels as an agent

You cannot see the window, and you do not need it.

```sh
loom list                       # 0. what levels are there?
loom show FILE                  # 1. read the map; rulers give coordinates
# 2. edit: fill, flood, place, set, move, copy, clear, grow. If any line fails, nothing is saved.
loom run FILE <<'END'
# whole-line comments are allowed
fill ground 40 23 6 2
place lantern 42 22
END
loom check FILE                 # 3. must print: ok
loom render FILE out.png grid   # 4. look at it, with a coordinate grid
loom render FILE out.png 30 15 40 22    #    and at real size, one screen
```

(Without installing: `cargo run --release -q -p loom --` in place of `loom`.)

Coordinates are tiles from the top left, starting at 0 0, and y grows downwards. A floor at row 30 means things stand at row 29. `loom help` lists tiles, kinds and edits.

New level: `loom new levels/NAME.level W H Title Words`, then `loom do FILE biome swamp` (or `fjord`) for another background.

**Things that behave**
- **Every room needs** (unless it is the inside of a building) one `campfire`, at least one `waterfall` to arrive by, and at least one `well` to leave by. `loom check` says what is missing, and that these can be reached without powers.
- Some things take a last word that says which: `place grave 40 28 swim` (`dash`, `leap`, `cling`, `swim`, `carry`, `chant`), `place item 12 28 shield` (`pipes`, `candle`, `sword`, `shield`, `boomerang`, `key`, `relic`). `set X Y WHICH` changes it later. `loom rooms` lists where every one of them can be found.
- `item` floats, so it needs no floor. It is picked up by touch, or by the boomerang.
- A grave may lie behind any power but its own. Items may lie behind any.
- Passages go one way: into a `well`, and out of a `waterfall` somewhere else. Join them with `loom link ROOM WELL ROOM WATERFALL`; `loom rooms` shows the whole world, and says if some room has no way back. Several wells may share a waterfall.
- `well` is 3 tiles wide and wants 4 clear cells above, because it is jumped into. Walking past it is safe, so it may stand on the main path.
- `waterfall` is 5 tiles wide and 8 tall. The hero falls out from halfway up and lands about two tiles towards the middle of the room, so keep that side level and free of harm.
- `grave` is a stone 2 tiles wide and wants 3 level tiles. Leave the 8 tiles above it open: the ghost floats there.
- `campfire`: think of the walk to it. A candle has to get here from the last fire without a scratch, so that walk is the room's first challenge.
- `vent` stands on the floor of a pool or on land. Its fire is about three tiles tall and rises from the water's surface. Vents in different columns burn at different times. Leave a way past that needs only patience.
- `wisp` floats anywhere, needs no floor, and flees the hero. Put it where the player will look, over water or beyond a ledge, not where they must go.
- `elder` is a tree 24 tiles wide and 19 high. Give it 45 level tiles with nothing over them, since it cannot move and the hero must.
- `leviathan` stands on a bridge of planks over water at least 12 deep, with 36 tiles of bridge and 15 clear above it. Nothing is seen of it until the pipes are played.
- A building (`cottage`, `hut`, `stavkirke`, `stabbur`) with a letter can be entered, as in `place cottage 21 39 c`. Without one it is scenery. Make a room for it with `biome indoors`, a `doorway` inside, thick `ground` for walls, and `loom link meadow c cottage a`, which joins the two both ways. Such a room needs no fire, well or waterfall.
- `scarecrow` goes up to 9 tiles either way over level ground, whenever the hero looks away. It is slower than a run.
- `cypress` may stand in water. It is 22 tiles tall and up to 11 wide.
- `hut` has a deck exactly three tiles above its feet. To make it standable, fill planks there, from four tiles left of the hut to four tiles right.
- `stavkirke` is 13 tiles wide and 17 tall, `longship` 14 by 8, `troll` 9 by 8 (and he wakes: give him 25 level tiles, 9 of them clear above), `stabbur` 8 by 8, `spruce` up to 15 tall. Give each a level floor and nothing in front of it.
- Caves are `hollow`, not `air`: air with earth behind it. Use `air` only where the sky should show. Water, planks and thorns take the cave's wall by themselves.
- Water is painted best in pools two to five tiles deep, one tile below the bank.

**A place for every way of moving**

Each room has somewhere that only the dash opens, and the same for the leap, the cling and the swim. A test insists on it for the rooms that ship. What works, with today's numbers in `tune.rs`:

| Opens to | Build | |
| --- | --- | --- |
| dash | a tunnel 3 tiles high with a gap 6 wide, thorns one tile below the floor | keep the roof low on both sides of the gap, or there is no way back |
| leap | a plank 6 to 9 tiles up | a plank, because walls can be clung to |
| cling | a sheer wall of 10 tiles or more | a double jump reaches 9 |
| swim | a flooded passage from a deep pool to a dry cave | the cave's floor just above its water |

`loom check` notes which power opens what, and refuses places that a hero can get into but not out of. Put something worth having in each, and never put the way onward there.

**What makes a good room**
- One clear idea, and one thing worth looking at.
- The way onward is visible from the way in. The secret is visible too, but not how to get there.
- Vary heights. Avoid long flat floors, single-tile steps in a row, and even spacing.
- Leave three clear tiles above every floor. Jumps of three tiles up and five across are comfortable; four and six are the limit.
- Frame views: a tree, a gap, a distant hill. Leave the sky some room.

## Before you say it is done

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace          # includes: every shipped level is sound
```

Then look at a render of what you changed. Then tick it off in `TODO.md`, add a line to `CHANGELOG.md` if a player would notice, and update this file if a rule changed.
