# The road

Each stage ends with something playable. Finish one before starting the next. Work from the top.

## 1. A meadow worth walking in  <- we are here

- [x] Text level format, edit commands, tests
- [x] Movement: run, variable jump, coyote time, jump buffer, corner forgiveness, planks, brambles
- [x] Painted countryside: sky, peaks, farmland, woods, turf, trees, cottage, props
- [x] Hooded hero: idle, blink, run, rise, apex, fall, dive, land, skid
- [x] Loom: window, commands, reachability check, headless render
- [x] Hollyhock Meadow, the default level
- [x] Title, settings, choosing a world, pause, touch controls
- [x] Candlewick Fen: water, will o' the wisps, marsh gas, a second palette and backdrop
- [x] Loom opens on a list of levels, and starts new ones
- [x] Items, candle and campfires, hearts, graves and ghosts, passages between rooms
- [x] Trollvik: the fjord, the northern lights, and a third palette and backdrop
- [ ] Play it together and tune `tune.rs` until it feels right
- [ ] Hero art pass: cloth that follows through, a turn, a longer idle (sits, looks at butterflies)
- [ ] Dust on landing and running, leaves shaken from bushes
- [ ] Gamepad support
- [ ] Sound: footsteps on grass and wood, jump, land, wind, birds
- [x] Settle the name: Before Now 2
- [ ] Write one page of story: who, why, what is wrong with the valley, and what came *before now*

## 2. A blade and something to fear

- [ ] Swing: grow the one swing into a chain of three, up, and down with a bounce
- [ ] Hit feel: freeze frames, sparks, push, camera nudge
- [x] Hearts, hurt, death, and a fire to wake beside
- [x] Save the journey at each fire, and carry on from the title
- [x] First creature from folklore: small, ground-bound, one honest attack
- [ ] Second creature: airborne, forces the player to jump
- [x] Creatures in Loom
- [ ] Show in Loom how far each creature will go

## 3. The first tool

- [x] Dash, second jump, wall cling, swimming and a second hand, each from a ghost
- [x] Start with nothing, and find pipes, candle, sword, shield and boomerang
- [x] `loom check` tells which ledges need which power
- [x] Put something worth having behind each power, in each room
- [ ] Real words for the six ghosts, in place of the placeholders in `game/src/app/camp.rs`
- [ ] Puzzle parts: lantern flame that can be carried, bells, weights, water levels
- [ ] Three rooms that teach, test and twist the lantern flame

## 4. A small world

- [x] One-way wells and waterfalls between levels, joined on Loom's map
- [ ] World map drawn by the hero as they explore
- [ ] Stream terrain chunks around the camera, for very large levels
- [x] Loom: selecting, copying and moving regions, also between rooms
- [ ] Give the fen its own creatures
- [ ] Something the fjord does that nowhere else does: slippery ice, or a wind that carries a jump
- [ ] Two villagers who want something, and remember what you did
- [x] First boss: the troll
- [x] Second boss: the leviathan
- [x] Third boss: the elder tree
- [x] Incantations, learned from bosses
- [x] Buildings that can be entered
- [ ] Something at stake in beating him, beyond a life

## 5. The slice

- [ ] Twenty minutes, start to finish, that we would show to strangers
- [ ] Key binding, volume, and more accessibility (hold or toggle, stronger outlines)
- [ ] Music: a theme per region that changes with danger and rest
- [ ] Watch five people play without helping them, then fix what they trip on

## Art ledger

Known weak spots. Beauty is the first pillar, so clear some of these in every stage.

- [ ] Distant hamlets are too faint to read as houses
- [ ] Mushrooms get lost among the flowers
- [ ] Brambles need a stronger silhouette, to read as danger at a glance
- [ ] Oak and birch have one form each; paint three, as the cypress has
- [ ] Still water should hold reflections
- [x] The hero swims, and drowns, in poses of their own
- [ ] Visible breath in the cold
- [ ] Tree crowns in the fen's backdrop are too round
- [x] Caves have earth behind them, not sky
- [ ] The inside of the earth could hold roots, burrows and old things
- [ ] A foreground layer: grasses and boughs passing close to the eye
- [ ] Choose how hand-drawn sprites (Aseprite) will sit beside painted-by-code ones

## Open questions

- What becomes of a ghost that is taken in? Is it a kindness?
- One long afternoon, or days that turn?
- What do the wisps want? They could lead somewhere, for a player who keeps their distance.
