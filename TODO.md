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
- [ ] Play it together and tune `tune.rs` until it feels right
- [ ] Hero art pass: cloth that follows through, a turn, a longer idle (sits, looks at butterflies)
- [ ] Dust on landing and running, leaves shaken from bushes
- [ ] Gamepad support
- [ ] Sound: footsteps on grass and wood, jump, land, wind, birds
- [x] Settle the name: Before Now 2
- [ ] Write one page of story: who, why, what is wrong with the valley, and what came *before now*

## 2. A blade and something to fear

- [ ] Attack: three-swing chain, up, and down with a bounce
- [ ] Hit feel: freeze frames, sparks, push, camera nudge
- [ ] Health, hurt, death, and a resting place that saves
- [ ] First creature from folklore: small, ground-bound, one honest attack
- [ ] Second creature: airborne, forces the player to jump
- [ ] An `enemy` kind in Loom, with patrol ranges shown

## 3. The first tool

- [ ] Dash, then wall climb: each changes how the meadow is crossed
- [ ] Ability gates, and `loom check --with dash` to prove what each one opens
- [ ] Puzzle parts: lantern flame that can be carried, bells, weights, water levels
- [ ] Three rooms that teach, test and twist the lantern flame

## 4. A small world

- [ ] Doors between levels, with quick, quiet transitions
- [ ] World map drawn by the hero as they explore
- [ ] Stream terrain chunks around the camera, for very large levels
- [ ] Loom: several rooms at once, and copying and moving regions
- [ ] Join the meadow and the fen, then give the fen its own creatures
- [ ] Third region, with its own palette and creatures
- [ ] Two villagers who want something, and remember what you did
- [ ] First boss, at the end of a real path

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
- [ ] The hero needs a swimming pose
- [ ] Tree crowns in the fen's backdrop are too round
- [ ] The inside of the earth could hold roots, burrows and old things
- [ ] A foreground layer: grasses and boughs passing close to the eye
- [ ] Choose how hand-drawn sprites (Aseprite) will sit beside painted-by-code ones

## Open questions

- Is the hero armed from the start, or given something?
- Do abilities come from tools, creatures or bargains?
- One long afternoon, or days that turn?
- What do the wisps want? They could lead somewhere, for a player who keeps their distance.
