# Changelog

What changed for players and level makers. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow [Semantic Versioning](https://semver.org).

## [Unreleased]

### Added
- Hollyhock Meadow and Candlewick Fen, the first two places.
- Trollvik, a Norwegian fjord by winter night: moving northern lights, a stave church, a longship, and a troll who stayed out too late.
- The hooded wanderer: running, variable jumps, wading, dropping through planks.
- Murky water, brambles, marsh gas fires and will o' the wisps.
- Three journeys kept side by side, saved at every fire and whenever a ghost is taken in.
- Three things to carry, one at a time: pipes, a candle and a sword.
- Campfires. Light the cold ones by carrying a candle's flame from one that burns; rest to mend and to change what you hold.
- Hearts. Any harm costs one and puts the candle out.
- A grave in every room. Play the pipes beside it, speak with the ghost, and take it in to learn to dash, to jump twice, or to cling to walls.
- Wells and waterfalls between rooms, and a map in Loom for joining them.
- Title screen, settings, pause menu and touch controls.
- Loom, the level editor, as a window and as commands.

- A shield. Hold its key and nothing ahead of you can harm you, though you walk slowly. You keep facing the danger even as you back away.
- A boomerang, which comes back to your hand and brings any item it touches.
- Two more ghosts: the Diver, who teaches you to swim, and the Porter, who lets you hold two things at once.
- Loom has been rebuilt: select, move, copy and paste things and whole areas, also between rooms; fill, pick and brush sizes; choose which ghost, item or letter a thing is; lead wells to waterfalls from the level itself; backgrounds with pictures; growing a level from any side; a list of problems to click on; a small map; play from the pointer; every key on one sheet.
- Edits `set`, `move`, `flood`, `copy`, `clear` and `grow`.
- Somewhere in every room for each way of moving: caves behind thorns for the dash, perches for the leap, cliffs for the cling, and drowned passages for the swim, each with something to find.
- Lives. Each one is another heart, for good.
- Scarecrows in the meadow. They stand still for as long as you look at them.
- The troll in Trollvik wakes if you play the pipes to him, and he is not pleased. He throws boulders, strikes the ground so that it ripples, and throws whoever he can catch. Beaten, he leaves a life.
- The elder tree, in a clearing left of where every journey begins. Play the pipes to it. Its roots come up under you, its acorns come down on you, and its boughs rake the ground; its leaves turn and fall as it weakens.
- Ripening, the incantation it teaches. While it is ready, each cut of your sword on a creature ripens a lost heart by half a berry, first green, then red. Harm does not undo it.
- The leviathan, in a great lake in the fen. Play the pipes on the bridge and it rises. It has four arms, which strike, drag you under, or throw you; only when all four are gone can the head be hurt, and then it breathes fire. Once it is dead the fires in the fen go out.
- Incantations. The troll's makes a fireball of a lit candle's flame. The leviathan's lights a candle for one heart. Q says the one you keep ready, and a new ghost, the Cantor, makes room for a second on R.
- A key, and four buildings to open with it: the cottage, the witch's hut, the stave church and the storehouse.
- A holy relic, which mends one heart every five seconds while you hold it. You can watch the berries of the next heart bud, swell green and turn red.
- The sword and the boomerang hurt creatures, and the sword breaks boulders in the air.
- Journeys can be deleted, with a button or the Delete key, after being asked once.
- A `hollow` tile for the inside of caves, with earth behind it.
- `loom check` finds places that a hero can get into but not out of, and `loom render` can show dark rooms `bright`.

### Changed
- Sitting by a fire brings back every creature in the room, and puts any great one you have not beaten back in its place, whole.
- You start with three hearts instead of five. Journeys already begun keep their five.
- When you fall, you wake seated at the last fire you sat by. Lighting a fire no longer heals you or changes where you wake.
- You set out with nothing. Items are found, and wait in your pack until you sit by a fire. Journeys already begun keep the first three.
- The same item or ghost can wait in several places. Once you find one, the others become lives.
- Deep water drowns you until you learn to swim. Swimmers move freely in it.
- A room can hold any number of graves.
- Loom makes a new room with one button, and its background is chosen inside.
- Candlewick Fen is now a dark night. You carry a small halo of light, a lit candle shows far more, and campfires, lanterns, marsh fires, wisps and wells all light what is around them.
- Rooms are joined by wells in place of stone gates. Jump into a well and you fall out of a waterfall in another room. Passages go one way.
- E sits you down beside a lit fire, which mends every heart. While sitting, E opens your pack; moving gets you up.
- Taking in a ghost, lighting a fire, lighting the candle and playing the pipes are now all seen being done.
- Springing from a wall goes a little higher, and not as far out.
- The sword is swung with the whole body: a coil, a step in, and a follow-through, standing, running or in the air.
- Loom shows dark places as if by day while you edit them, and as they are when you try them out.
- The game is now called Before Now 2, and its program `before-now-2`.
- R no longer starts again. The pause menu can take you back to your last fire.
- "Play" opens your journeys. Rooms are no longer chosen from a list; every journey starts in the first.
- Jumps, second jumps and springs from walls go higher, and the dash goes further. A full jump now clears five tiles.
- The fen's wisps are round, cold lights in place of little flames.
- Barrows are now gravestones. Levels that say `barrow` still open.
- A level that cannot be read no longer stops the game from opening.

### Fixed
- Esc now pauses the game. The same key press used to close the menu it had just opened. P pauses too.
