# Minutes of play

One minute of play for each kind of game that the engine is weighed against, the *profiles* of the
[roadmap](ROADMAP.md#vision), written as what the engine must do in it. A contract is read against
all of them before it is decided, so that a need it forgets is seen before any code
([ADR-0346](adr/0346-three-games-lead-realistic-in-two-views-stylised-action-2d-a-minute-of-play-for-the-others.md)).
A minute describes a kind of game, not one that will be made.

- [The minutes](#the-minutes), three that lead first.
- [The contract's questions](#the-contracts-questions): each question of
  [ADR-0345](adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md)
  against each minute.
- [The time that each minute leaves](#the-time-that-each-minute-leaves), from which
  [M7.0b](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-7.md#m70b--the-trial) writes its limits.
- [What the questions leave out](#what-the-questions-leave-out), and what
  [M7.0c](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-7.md#m70c--the-contracts-decided) answered.
- [What no stage serves](#what-no-stage-serves).

Whoever plans a stage reads the minutes that it touches again. A genre that joins the profiles brings
its minute and its row in each table. The roadmap's profile of management and turn-based strategy has
two minutes: one never stops, the other waits.

## How to read them

Every figure says where it comes from:

- `~60`: estimated here, to be replaced by a measure;
- `400 [1]`: published; the number is that of the [source](#sources), read, not measured by us;
- *set*: decided already, in the [quality bar](quality-bar.md) or a page of rules;
- *measured*: taken on the engine, in [`measurements.md`](measurements.md), by
  [the trial](measurements.md#m70b-the-trial-of-physics-and-of-the-worlds-copies-ryzen-7-7800x3d) first;
- *worked out*: arithmetic on the figures beside it.

A *step* is a fixed step of the simulation, a *frame* an image. A *thing* is whatever the simulation
holds: a person, a door, a wall. It is *awake* when the step looks at it. A *pull* is gravity as one
body feels it, its direction, "down", and its strength.

### What every game asks

Written once. A minute adds to it, or says what it puts in its place.

- **Runs.** 60 steps a second (*set*, today's default), whatever the number of frames. At the Steam
  Deck's 40 frames a second, *set* for a realistic game, frames hold one step and two in turn.
- **Presses.** An answer within the quality bar's *input to present*. A menu answers in the frame
  itself, at real speed, while the game is slowed or paused. A device is changed in the middle of a
  fight; what it held down is let go when it is unplugged, or when the window loses the keyboard.
- **Kept.** Several saves, written while the game goes on, without a late frame; everything in one
  save is of one same step. Read by a later version, on another system, on a machine of another tier.
  A suspend at any step, then the game as it was. In a development build, the last ~10 s taken back.
  Recorded runs, for tests. A full disk, or a clock that the player sets back, loses nothing.
- **Shown.** What moves is drawn between its last two steps. ~32 to 64 sounds heard at once, chosen
  among ~200 to 500. Captions. Vibrations. Loose things, sparks, rubble, cloth, more or fewer by tier,
  which strike the walls and which no rule reads.
- **Others.** Nothing, unless the minute says so.

## The minutes

### The realistic open world

*Leads the stages.* The player crosses a crowded street in the third person, looks closer in the
first, fights off three men, gets off a horse and into a car taken from the traffic, drives away at
300 km/h, crashes into a wall, and enters a house on foot.

- **Runs.** ~20,000 things loaded, ~2,000 awake. ~300 people who walk, ~60 with a full mind that
  decides ~2 to 10 times a second (a published crowd: 10,000 people, 40 full minds [15]); thousands
  farther, lighter, the quality bar's three levels of life. A fight as in stylised action, at one
  speed for all. The rider's pose follows the horse's, which follows the ground, in one step. ~30
  cars in the traffic, simple; the player's simulated finely, 400 times a second [1], some of its
  parts 1,000 [2]. ~1 or 2 bodies that fall and catch themselves (published, one led by a trained
  network: 0.34 ms each [18]). At 300 km/h, 83 m of street enter and leave each second (*worked
  out*).
- **Presses.** Walk, look, aim, throttle, all analog. The view changes at any step; the aim does not
  move with it. A blow asked ~150 ms early is kept.
- **Kept.** A save written by itself ~2 times a minute, at 300 km/h too. ~10,000 facts of the story,
  and each thing changed: a shipped game of this kind had to lift a limit of 8 MB on its saves [19]. A
  mission lost starts again from a save. The player waits for the evening: the hour leaps, and each
  person is where the new hour wants them.
- **Shown.** A cockpit seen from inside, hands on the wheel, mirrors; the same body from outside. The
  motor heard from what the fine car does between two steps. Music that follows the chase. Rain comes:
  the road is wet, dry under an awning, and tyres slip on it. A street without a lamp, still read. A voice
  behind a door, clear once it opens.
- **Others.** Nothing.

### Stylised action

*Leads the stages.* A party of four, one of them in the field. The hero dodges at the last instant,
which slows the enemies and not the hero, strikes, and gives way in the middle of the blow to a
friend, whose great attack takes the camera.

- **Runs.** ~15 enemies and a giant whose ~10 to 30 parts break. ~5 to 20 blows a second, each landing
  during ~3 to 10 steps, drawn a little towards its target. A blow holds the two bodies that met for
  ~3 to 10 steps, the others going on (published: 50 and 100 ms in a 2D game that holds everything
  [16], 10 images in a fighting game [23]). The enemies at ~0.2 of their speed for ~2 s; the hero,
  and the three out of the field, at full speed. An enemy struck upwards stays in the air: its own
  pull, for some steps. ~300 thrown things.
- **Presses.** ~5 a second, each kept ~200 ms if it comes early, counted by the player's clock while
  the body is held or slowed. Some cancel the blow in progress; a tap is not a hold. A dodge counts
  if it comes within ~100 to 200 ms of the blow. Seen ~54 ms after the press at 40 frames a second
  (*worked out*: a frame and a half, then a step late). The change of character shows at the next
  step: the four are loaded, and the one who leaves ends its blow in the field.
- **Kept.** The party, where it rested, what it opened. A lost fight starts again within ~1 s.
- **Shown.** The great attack, ~2 s of staged camera from any place, then the fight as it was, with
  what was left of the slowing. A scene skipped ends as if it had played. Movement drawn 12 or 24
  times a second while the blow's zones move at every step; a blade's trail finer than a step. Hair
  and clothes held and slowed with their body. Music that changes on its beat, ~0.5 s away at most. A
  voice cut by another.
- **Others.** Nothing.

### The 2D game

*Leads the stages.* Five rooms crossed at a run, a jump at the edge of a ledge, two enemies, a boss,
a death, and the last place of rest again.

- **Runs.** ~50 to 300 things awake in a room, ~300 rooms on the map. The hero is a box, moved
  exactly: neither bounced nor pushed by a solver of forces. Lifts and boats carry it. Its pull is
  halved at the top of a jump [16].
- **Presses.** A jump asked ~0.1 s before the ground, or still taken 0.1 s after the ledge, cut
  short within 0.2 s, a corner forgiven by 4 pixels [16]. The hero answers at the next frame.
- **Kept.** What is found, opened and beaten; the place of rest. After a death, play again in ~1 s.
- **Shown.** ~5 to 10 layers of depth, ~20 lights, ~1,000 particles, images drawn by hand 12 or 24
  times a second, whose texels stay whole while the camera glides at 240 frames a second. The next
  rooms loaded behind the present one.
- **Others.** Nothing; but a player who times the run counts steps, alike on every machine, and proves
  it: the presses run again on the build that they were played on.

### The space opera

The pilot leaves a city, climbs above the planet, sets the autopilot, gets up and walks through the
ship while it turns and comes down on another world, where a town that a choice destroyed is missing.

- **Runs.** A ship at ~3,000 m/s, 50 m a step (*worked out*), its inside of ~1,000 things, awake,
  that move with it; ~4 people who walk there, their "down" the ship's. Two planets ~10⁹ to 10¹² m
  apart: at that speed, four days to ten years (*worked out*), so that the ship then travels in a
  second way, at least 280 km a step to cross the shortest distance in a minute, and strikes nothing
  meanwhile. ~200 things
  awake outside.
- **Presses.** Six axes and a throttle at the controls; the controls of a walker a step later.
- **Kept.** Where the ship is, and who stands where inside it, moving; who is dead, which places are
  closed. Saved during a landing too.
- **Shown.** No loading noticed: at 50 MB/s read at most (*set*), the ~4 GB of a new place take 80 s
  (*worked out*), so that the descent lasts that long, or the place holds less. The ground seen from
  the sky, the ship's inside and its instruments, the same outside through a window.
- **Others.** Nothing.

### The turn-based story

One turn of a fight, from its menu to its end, then an evening with a friend whose answer the player
chooses.

- **Runs.** ~10 characters. Nothing moves in the simulation while a menu waits. An action is worked
  out in one step, then shown during ~3 s.
- **Presses.** ~4 choices to an order, each answered in the frame itself, with a gamepad alone. A
  press in time with the blow, within ~100 to 300 ms, which softens it: the result waits for it, and
  what is shown until then counts in steps. Everything shown can be skipped, or run ×3.
- **Kept.** Saves between fights. A lost fight started again from its first turn, the same dice or
  others, as the game chooses. ~5,000 facts, a calendar, the lines already read.
- **Shown.** A camera placed by the scene, faces and mouths, 3D within the menus. A gauge falls when
  the blow lands, though the result, without such a press, was known ~1 s before.
- **Others.** Nothing.

### The painted party

Three companions fight ~8 enemies. The player opens the orders: the fight slows almost to a stop,
the menu and the camera do not. Two orders are given, and the fight takes its speed again.

- **Runs.** 60 steps for each second of the game. At a twentieth of the speed, a step comes every
  333 ms (*worked out*). Two companions led by the machine.
- **Presses.** The camera and the menu at real speed. An order is seen as taken at once, and played
  from the next step, up to 333 ms later.
- **Kept.** Saves outside fights; a fight started again.
- **Shown.** A sword's arc crossed slowly: ~20 images between two steps at 60 frames a second, where a
  straight line between them shows. Sounds that began at full speed stretch or fade; music stays.
- **Others.** Nothing.

### The small horror

A corridor walked for the tenth time, a torch in hand. Behind the player, a door has gone. It went
while nobody looked.

- **Runs.** ~1,000 things, ~10 that move, one presence with a mind. ~50 things ask at each step
  whether the player sees them. The end of the corridor leads to its start.
- **Presses.** Walk, look, push a door by degrees, hold one's breath.
- **Kept.** The pass, and what was already shown, so that a fright is not played twice. Resumed at the
  start of the pass.
- **Shown.** Near-darkness, a torch whose shadows move, a mirror, a screen. A breath placed behind the
  head, a footstep muffled by a wall, silence. The way from the corridor's end to its start seen and
  heard without a seam.
- **Others.** Nothing. But a wider screen sees more, so the door goes at another step.

### The massive online world

~500 players meet a giant in one place. Each picks a target and strings its skills together.

- **Runs.** A server at 30 steps a second for 2,500 players and 7,000 characters, spread over several
  machines [13]. In one place, 500 players make 250,000 pairs of who sees whom (*worked out*). A
  player's machine runs its 60 steps, for its own body alone: two lengths of step for one body.
- **Presses.** A skill each ~1.5 s, the next asked ~400 ms early. One's own movement and gesture at
  once, the result ~100 to 200 ms later.
- **Kept.** By the servers, for years: each thing won or traded changes hands once, even if a machine
  stops in the middle. ~800,000 writes in 30 s for a whole world [13]. Nothing by the player's.
- **Shown.** ~500 people, each of its own making, ~200 names, the warnings of the giant above every
  other effect.
- **Others.** The nearest ~100 told at each step, the others more rarely. A player walks from one
  server to the next without noticing. Under too great a crowd, a published game slows time for all
  alike, down to a tenth [14].

### The competitive shooter

Ten players on a server. One turns a corner, fires twice, and is killed by a third whom only the
sound of footsteps gave away.

- **Runs.** 128 steps a second on the server, 7.8 ms each, of which one match may take 2.3 ms so that
  three share a core [6]. Ten players here, ~100 in some games of the kind. ~200 thrown things and
  shots in the busiest second. The fallen and the casings, on each player's machine alone.
- **Presses.** The mouse ~1,000 times a second. A shot at its exact moment within the step, from where
  the eye was then, along the aim of that moment. Seen within one frame, 6.9 ms on a modest computer
  (*set*).
- **Kept.** No save, but a round put back from a file after a server's fall. The match as states, any
  moment of it found within ~2 s, played again after an update. The last ~10 s of everyone, kept by
  the server and sent to one who dies, who sees that death from the other side while the match goes
  on: ~1 to 13 MB (*worked out*, ~100 to 1,000 bytes a body),
  there within ~2 s.
- **Shown.** The others in the past, oneself in the present. Two updates late: 100 ms where the
  server sends 20 a second [7], 16 ms at 128 (*worked out*); a published game aims at one update,
  and its good players feel 20 ms more or less [24]. Footsteps heard with their direction and their
  floor; the team's voices. The arms seen are not the body that is shot at.
- **Others.** The server takes the others back to where the shooter saw them, their poses and the
  doors too, between two steps, among the last second that it keeps [7]; a published server works the
  poses out one step in four [6]. When a player's input has not come, it guesses one, and the guess
  stays [24]; the player's machine runs a little ahead so that this is rare. When the server answers
  otherwise than foreseen, that machine takes its own body back and runs it again, 13 steps for a
  round trip of 100 ms (*worked out*), and the image glides to the new place. It is never told of an
  enemy whom it can neither see nor hear. One cut off comes back within ~30 s.

### Co-op hosted by a player

Four friends in a truck. One drives; the others stand on its bed, throw crates at each other, shout,
and fall off. Then the one who hosts goes to sleep.

- **Runs.** ~300 bodies awake, 4 people whom the physics pushes and who rise again, one vehicle with
  people standing on it.
- **Presses.** Grab, throw, drive. One's own body answers at once, though it stands on a truck that
  another machine drives: run again, it needs the truck where it stood at each of these steps.
- **Kept.** The host's save. A friend who comes back next week finds what they carried.
- **Shown.** Voices from the mouths that speak, muffled by a wall. Bodies that stumble the same way
  for all.
- **Others.** ~1 Mbit/s to each player, the nearest things first; a friend who comes in the middle
  takes the whole state, 30 to 50 MB in a game where everything breaks [17]. At that pace, 10 MB take
  80 s (*worked out*): the nearest first, or a wider link for a moment. When the host leaves, or
  vanishes, another machine goes on within ~5 s, from a step ~1 s old at most, with the same names and
  the same dice. Those 5 s carry 0.6 MB: it holds the whole beforehand, kept up to date. One save
  goes on, not two.

### The fighting game

Two players on two machines, ~5,000 km apart, trade blows whose openings last two steps.

- **Runs.** 60 steps a second, never fewer: a step is the unit of the rules. Two bodies of ~100 bones,
  ~20 thrown things, cloth that hits nothing.
- **Presses.** ~10 a second a player, read by the step, in sequences of ~10 to 20 steps. An opening
  lasts ~1 to 3.
- **Kept.** A fight as its inputs, watched again until the next version of the game. In training, a
  moment kept and taken back ~10 times a minute.
- **Shown.** The late input changes the past: a sound that should not have begun must stop. Nothing
  plays twice.
- **Others.** The inputs alone, each with its step. One that comes late takes the world back up to
  8 steps, run again within 16 ms [5]. The machine ahead slows by ~1 % to wait for the other. Each
  tells the other its hash: they may run on different systems.

### The strategy of thousands

Eight players, ~5,000 units. One sends 300 of them across a bridge while a base falls elsewhere.

- **Runs.** 22.4 steps a second [8]: ~45 ms each, the same on every machine. ~5,000 units that seek a
  target, ~500 at each step; ~50 paths asked at each step at most, the others waiting their turn.
- **Presses.** ~5 orders a second a player at the busiest. The unit answers by voice and mark at once,
  and moves ~100 to 250 ms later (published, on the networks of 2001: two turns of 200 ms later [9]).
- **Kept.** The whole game saved in the middle. A replay of half an hour: ~1.4 MB of orders, or
  ~2.4 GB of states (*worked out*: 5,000 units, 12 bytes, 22 times a second).
- **Shown.** ~5,000 units moving smoothly between steps 45 ms apart, a map of the whole, what lies in
  the fog hidden.
- **Others.** Orders alone, played at the same step by all, and a hash at each step. The slowest
  machine sets the pace for all: none may drop time. One who joins receives the whole state, 80 s
  for 10 MB at 1 Mbit/s, then catches up: ~40 s if a step takes 15 ms, ~4 min if it takes 33 (*worked
  out*).

### Survival and building

Ten players on a server that never stops. One raises a wall and levels a hill, another cooks; at
night, a horde breaks forty pieces, and a roof falls. The others sleep, and it is morning.

- **Runs.** 20 steps a second [10]. ~500,000 pieces kept, ~20,000 around each group of players, each
  held by others: one removed can bring down hundreds. The ground made from a seed by each machine,
  the same to the last bit on every system; trees without a state until one is cut. ~200 creatures,
  whose ways change with each wall built or broken. ~10,000 slow things, a crop, a furnace, each due
  at a step known in advance. Whether a room is closed, worked out when a wall changes. A boat built
  of pieces, walked on while it moves.
- **Presses.** ~5 pieces a second, each shown at once, before it is set, as a see-through preview. A
  hill dug by degrees, solid under the feet ~100 ms later. Blows struck at others seen ~100 ms in
  the past, two updates (*worked out*). A button held for minutes, or made a switch.
- **Kept.** What changed, by region, ~once a minute, without stopping; at most ~1 min lost if the
  server falls. The regions and what each player carries are of one same step: otherwise, a fall
  doubles or loses what went from one to the other, a known fault of a published game [10]. The
  version of what made the ground, with it. A death, written at once. Several older copies; a region
  put back alone. A place left for a week has grown when someone comes back. After a night slept
  through, the hour has leapt, and each slow thing says whether it waits for an hour or for a step. A
  piece that an absent mod brought is kept, not deleted.
- **Shown.** Shapes that nobody modelled, made while the game runs: walls joined into one, a hill dug,
  the light that a new door lets in, a base of ~10,000 pieces seen from afar, ~100 to 500 lights set
  by the players.
- **Others.** A player's machine runs 60 steps a second, for its own body alone; the rest is the
  server's. A base of ~10,000 pieces sent to one who arrives, within ~5 s, the nearest first; ground
  that nobody touched is not sent. The server refuses what a player may not do. A piece set by a
  player bears a name of its own until the server gives the true one. The body of one who is away
  stays. A person visits another world with what they carry, and a building is set twice, each time
  under new names. Mods compared before one joins.

### The racing game

Twenty cars at 300 km/h, two friends side by side on one screen. A touch, a spin, ten seconds taken
back, and the line.

- **Runs.** ~120 to 240 steps a second for each of the 20 cars, the same rules for all. 83 m of track
  a second.
- **Presses.** A wheel, triggers that push back, two gamepads, each its player's.
- **Kept.** The last ~30 s, any moment of it: 20 cars, their drivers' minds, the marks and the
  debris, ~11 MB (*worked out*: 300 bytes a car, 60 times a second). The best lap as a *ghost*, a
  car that passes through the others, ~100 kB for 90 s, four states a second and curves between
  them, still raced against after years of updates. The race watched again from any camera, ~11 MB
  for five minutes, six states a second (*worked out*).
- **Shown.** The way back itself, played backwards, sound included. Two to four views. Bodywork that
  bends.
- **Others.** Each machine right about its own car; two cars that touch agree on it. A lap that others
  compare is proven: the presses kept, and run again on the build that they were played on, as a
  published game does [25].

### The driving simulation

A wet lap in a cockpit, the hands on a wheel that pushes back.

- **Runs.** The player's car 400 times a second [1], its dampers up to 1,000 [2], tyres, suspension,
  motor; ~30 others
  at ~400. The track's own state, rubber, water and heat, ~240,000 cells (*worked out*: 5 km by 12 m,
  half a metre each), those under the cars at each step.
- **Presses.** The wheel read, and its force written, 333 [1], 360 [3] or 400 [4] times a second,
  evenly: the last had tried 2,000, and came back. A gear at its moment
  within the step.
- **Kept.** The lap timed to the millisecond, a sixteenth of a step. ~200 measures of the car, ~100
  times a second, compared with another lap's. Settings of a car, exchanged.
- **Shown.** The true angle of the screen, three screens, mirrors, the head that turns. The motor and
  the tyres heard at every sub-step.
- **Others.** As the racing game. Dashboards and moving seats beside the machine read the car's state,
  by the network [20].

### Management

A city of a million things runs at ×3. A road is cut; three thousand trips change; the player reads
why on a curve.

- **Runs.** ~1,000,000 things simulated, ~100,000 that move. 10 [11] to 60 [12] steps a second at ×1.
  Each thing looked at every ~1 to 30 s, a share at each step; published, a thirtieth of the people
  each day [21]. Paths asked by thousands, answered over many steps.
- **Presses.** Build, cut, read. The interface answers while the simulation is at its limit: a
  published game of this kind aims at 30 frames a second, and at an interface that never stutters
  [22]; the quality bar's 60 are counted here.
- **Kept.** ~64 to 100 MB, by itself every ~5 min, without a stop. What was built can be taken back,
  the city having lived on.
- **Shown.** From the whole city to one window. Tables of ~100,000 rows, curves, a colour over the
  map, all of one same step.
- **Others.** Nothing.

### Turn-based strategy

Six soldiers. The player tries a path, sees what the enemy would do, takes the move back, fires,
and ends the turn. The enemy thinks.

- **Runs.** ~50 units on ~10,000 cells that can break; or, on a map of the world, ~100 nations and
  ~50,000 things, a turn of ~1 to 30 s of work. The enemy tries ~1,000 to 10,000 moves on copies of
  the world, in ~2 s, with other dice than the real ones: with those, it would know who misses.
- **Presses.** What an order would do shown as the pointer moves, within ~2 frames, as chances, never
  as the throw to come. Taken back at once.
- **Kept.** ~30 orders of a turn, each of which can be taken back: where dice were thrown, they come
  back too, or taking it back is refused, as the game chooses. A save at each turn. A game played by
  letters: the state sent, the other's turn watched.
- **Shown.** The enemy's turn as it was decided, then skipped. The interface alive while the enemy
  thinks.
- **Others.** The state or the orders, once a turn; the machines may differ.

### The precise platformer

A tower of thirty rooms, and twenty deaths a minute. In one room, "down" is the wall; in the next,
the centre of a small round world.

- **Runs.** ~300 things in a room. "Down" turns over ~0.3 s, or little by little as one walks around
  a world ~20 m across. Two pulls meet at a border.
- **Presses.** As the 2D game's. "Left" stays what the player means while the camera rolls over.
- **Kept.** The room as it was, put back within one frame at each death. The best run as a ghost.
- **Shown.** At 240 frames a second, a hero whose jump shows at the next frame. A camera whose "up"
  follows without making anyone sick.
- **Others.** Nothing; times compared between players and proven, as in the 2D game.

### The branching story

Two people quarrel. The player has eight seconds to answer; a door slams ten hours later because of
it. The story shows its tree, and the player goes back to a chapter.

- **Runs.** ~5 people, faces included, in one place. The time to answer runs on game time.
- **Presses.** A choice among ~4 in ~8 s, which a setting makes longer or endless. A button at its
  moment, ~0.5 to 1.5 s, which a setting plays alone.
- **Kept.** ~5,000 facts and every choice, with the version that asked it. The state at each of ~40
  chapters, for years, through updates that add and cut scenes. Lines already read.
- **Shown.** Whatever is chosen follows without a wait: ~4 scenes read ahead in 8 s, 400 MB at the
  50 MB/s *set* (*worked out*).
- **Others.** Nothing.
- **Runs, without a player.** Every branch reached: ~10,000 ways through the choices and the facts
  alone, the scenes not played. ~40 ways with their scenes, without a window, ~100 times faster than
  played: 6 min each for a story of ten hours (*worked out*).

### The stealth and systems game

A guard sees by the light. The player shoots a lamp out, oil runs, fire follows it, the guard's
friends come. The player saves, tries, loads, tries again.

- **Runs.** ~30 guards who see and hear ~5 to 10 times a second, each looking at ~3 points of the
  player under ~8 lights. ~50,000 cells of fire, water, smoke and current, ~10 times a second where
  something burns. ~500 things that any of them moves, breaks or lights.
- **Presses.** Lean, walk by degrees, throw. A quick save and a quick load, ~5 a minute.
- **Kept.** Everything in the middle of its motion: a bottle in the air, a suspicion half grown, a
  fire. Written within a frame, read back within ~1 s.
- **Shown.** How well lit the player is, the same as what the guards see. A sound that the guards hear
  is a fact of the world; the loudspeakers may be off.
- **Others.** Nothing.

### Life and making

The player makes a face, raises a house, wires its lamps, then lets a family live in it at ×3, and
gives the house to a stranger.

- **Runs.** ~8 people with needs, looked at ~once a second, who choose among what ~5,000 objects
  offer; ~200 neighbours, coarser. Up to ×20 while all sleep: 30 steps in a frame at 40 a second
  (*worked out*).
- **Presses.** A wall drawn, an object turned, coloured, put back: ~100 orders taken back, the family
  stopped or not. A face that follows a slider in the frame itself.
- **Kept.** The house and each person, for years, through updates and packs of objects that come and
  go. A person as ~2 kB of parameters.
- **Shown.** Walls cut away to see inside; light that changes as a wall rises; clothes on any body.
- **Others.** A house and a person sent as files, read by a stranger's machine as files that may be
  hostile, with objects that it may not have.

## The contract's questions

One table, cut in four to be read. *Every game* is what all ask; *as all* means nothing more.

### The step

| Minute | Threads, and changes deferred | Order that queries promise | Arithmetic | Randomness and identities | No window, no GPU |
|---|---|---|---|---|---|
| **Every game** | Systems on every core; what they create, destroy or move waits for one point of the step | The same walk at each run of one build | The same bits on one build and one platform | Drawn from the engine's seed, a stream for each use, so that a spark more never changes a drop; what a step makes again bears the same name | The replay check in CI |
| Realistic open world | ~60 minds and ~30 cars at once; ~1,000 things of a street enter in one step | As all | As all | A street left and found again holds the same people | A day of the city lived in minutes, to find who gets stuck |
| Stylised action | A body enters within a step; the one it replaces leaves when its blow ends | Two blows in one step, or a blow and the dodge: who wins | As all | Critical blows and drops | Fights played by agents, to balance them |
| 2D game | One thread is enough on the minimal tier: spreading the work may cost no more than it gains | Which lift carries the hero first | As the precise platformer, when a run is timed | Little: the same room each time | Rooms finished by recorded runs |
| Space opera | ~1,000 things follow one ship | As all | As all | As all | As all |
| Turn-based story | One thread | Order of the turns | As all | The dice of a fight, kept with its start | A fight in milliseconds, to balance |
| Painted party | As all | As stylised action | As all | As stylised action | As all |
| Small horror | One thread | As all | As all | What changes at a pass, from the pass's number | A hundred passes, to find one that cannot end |
| Massive online world | One place on every core of a server; ~500 bodies come and go | Who loots first | Each server right about its place: no other need match its bits | Names given by servers, one of each among all | The server itself |
| Competitive shooter | Little: three matches share a core | Two shots in one step: both land, or the first by its moment | Player and server on two systems: near is enough, the server corrects | Spread of shots known to the server, never to the player before it | The server itself |
| Co-op hosted | ~300 bodies on every core | As all | As the shooter | Passes to the new host with the state | The host may have no window |
| Fighting game | One thread, little to do | Both players' blows in one step: neither side favoured | The same bits on Windows and Linux | The seed in each copy | Thousands of fights, to balance |
| Strategy of thousands | ~5,000 units on every core; ~100 deaths and births in a step | The same walk on every machine: it decides who fires first | The same bits on every system | The same draws on every machine, whatever each one shows | A game replayed as fast as its steps allow, to find where two machines part |
| Survival and building | ~10,000 pieces of a base enter; hundreds may leave as a roof falls | Which piece falls first | The ground from its seed: the same bits on every system, for years. The rest as the shooter | Names given by the server, kept for years | The server itself, for months |
| Racing game | 20 cars on every core | Who hits whom in a crowd | As all for a ghost, which is states; as the precise platformer for a time compared | As all | Drivers trained and laps checked |
| Driving simulation | 31 cars, each on one core, between two meetings with the track | As all | As the racing game | Gusts and rain, from the race's seed | Laps driven alone, to check a car against real figures |
| Management | A million things in dense arrays, read by many, written once | Who takes the last job | As all; as strategy if played by several | A stream for each system | Ten years of a city in an hour |
| Turn-based strategy | Copies of the world, one or more a core, each stepped alone | Order of the units | As all; the same on every system if orders alone are sent | In the copy: a move taken back throws the same dice, a try throws others | The enemy against itself, thousands of games |
| Precise platformer | One thread | Which of two pulls wins | As all; the same on the server that proves a time | None, or the room's | Every room finished by a recorded run |
| Branching story | One thread | As all | As all | A choice drawn by chance, kept as a fact | Every branch of the choices; ~40 ways with their scenes, ~100 times faster than played |
| Stealth and systems | Cells and guards on every core | Fire and water meet: the same winner | As all | Where a spark falls | Chains of reactions run until they rest, to find one that never does |
| Life and making | People at once, one object for one of them | Who takes the last chair | As all | Tastes and moods, from each person's seed | A family lived for a year, to find who starves |

### Time and input

| Minute | A group faster than the step | Slower work, spread by state | Inputs | Animation that moves bodies |
|---|---|---|---|---|
| **Every game** | None | Minds and senses, a share at each step | Named actions, each with its player, its step and its place in it; *nothing came* is not *nothing pressed* | The feet and what strikes follow a pose worked out in the step, by the time of its body |
| Realistic open world | One car, 400 to 1,000 a second; joined by a car of the traffic at full speed, left the same way | People and cars, coarser as they are farther | Where the player looks, though the view is not the simulation's | A horse, then its rider; a fall that catches itself, a body thrown by a bumper, a hand on a door |
| Stylised action | None; but bodies slower than the step, or held | Who may attack, chosen among ~15 | Kept ~200 ms by the player's clock, though the body is held; cancels a blow | A blow's zones along its arc, its strides |
| 2D game | None | As all | Kept 0.1 s either way | A box; the blade's zone from the drawing whose number the simulation holds |
| Space opera | The ship, if a step is too coarse for it near the ground | What is far below | Two sets of controls, one after the other, changed at a step | A walk on a floor that turns |
| Turn-based story | None | None | Kept while a sequence is shown; one in time with the blow changes it | None; the length of what is shown before the blow counts in steps |
| Painted party | None | As all | Taken when no step comes for 333 ms | As stylised action |
| Small horror | None | One mind | Where the player looks, and the shape of the screen | The body seen from its own eyes |
| Massive online world | None; the player's machine makes two steps for one of the server's | Far players told more rarely | Kept ~400 ms; numbered, so that the server says up to which it took; one that is missing | Small: a skill has its time, not its arc |
| Competitive shooter | None, or a shot traced within the step | None | Moment within the step, to ~1 ms, the eye and the aim of that moment; one that is missing is guessed | The pose decides what a shot meets, on the server too, at a past moment between two steps |
| Co-op hosted | A vehicle, perhaps | Far crates sleep | From four machines, late or lost | All: people are pushed, fall and rise |
| Fighting game | None | None: a step holds all the rules | By the step; one player's, late, for a step already run | The pose is the rule: zones of each step, two bodies in one hold |
| Strategy of thousands | None | Targets and paths, a fixed count at each step | Orders, for a step to come | None in the simulation: a blow has its time |
| Survival and building | None; the player's machine makes three steps for one of the server's | Crops and furnaces, each due at its step or its hour; the horde's ways, asked again when a wall changes | From ten machines, late or lost | A blow, a tool |
| Racing game | Each car, if not the whole step | Drivers' minds, each few steps | Analog, two players on one machine | None but the drivers seen |
| Driving simulation | 31 cars; the wheel's force leaves it 333 to 400 times a second | Track's heat and rubber | 333 to 400 readings a second, each at its sub-step | Hands on the wheel, for the image alone |
| Management | None | Nearly all: a million things, a share at each step | Orders; the speed is one | None |
| Turn-based strategy | None | A turn's work, over many frames | Orders, each with what it would do shown first | None: as the turn-based story |
| Precise platformer | None | None | As the 2D game; read against the camera's "up" | A box or a capsule |
| Branching story | None | None | A choice and its moment; none is an answer too | Faces and hands, for the image alone |
| Stealth and systems | None | Senses; cells only where something happens | By degrees | A guard knocked down, dragged, carried |
| Life and making | None | Needs, once a second | Building, the family stopped or not | A person sits on a chair made another day |

### State

| Minute | Copied, put back, run again | Seen and heard by step | What a recording holds |
|---|---|---|---|
| **Every game** | A copy while playing, to write a save from, all of one step; put back at a load | Each sound, flash and vibration is an event with its step | Inputs, for tests, on one build |
| Realistic open world | ~8 MB, ~2 times a minute, while driving | The crash's sounds, each at its moment | As all, with the step at which each street arrived |
| Stylised action | A fight's start; the time of each body and its pull are in it | Hits, held steps, the camera taken and given back | As all |
| 2D game | A room, at its door | Footsteps and blows on the drawing whose number the step holds | As all; a timed run's presses, to prove it |
| Space opera | As the open world, two places held while landing | The step at which one world replaces the other | As the open world |
| Turn-based story | A fight's start | A result known at one step, shown ~1 s later | As all |
| Painted party | As stylised action | A sound begun before the slowing | As all, with the speed |
| Small horror | A pass's start | A sound that begins as the player looks | As all, with what the player could see |
| Massive online world | A player's own body, put back and run again; never the place | The warning before the blow | The servers' record of what changed hands |
| Competitive shooter | ~10 kB, at each step: one body; 13 steps run again. The server: a second of poses and doors, ~10 s for the death seen again | A shot heard at once, its hit once confirmed | States, sent already, watched later and across versions |
| Co-op hosted | One's own body, ~6 to 10 steps, over a truck where it stood; the whole for one who comes in, and kept ahead by the next host | A crash foreseen that did not happen | As all |
| Fighting game | ~100 kB, at each step; up to 8 steps again, then the present one, in one frame | Begun wrongly: stopped. Begun already: not again | Inputs of a fight, for players |
| Strategy of thousands | The whole for one who joins, then thousands of steps at full speed | The unit's answer at once, outside the simulation | Orders, for players: states would weigh ~2.4 GB |
| Survival and building | What changed, by region, with what the players carry, at one step; a body and a piece set ahead, ~10 steps of the player's machine | As all | None for players; the server's record of who built |
| Racing game | States of ~30 s, any of them put back | Played backwards | States: a ghost and a race, across versions; the presses too, to prove a time |
| Driving simulation | The start of the lap | Engine and tyres at each sub-step | States of the car, compared for years; the presses too, to prove a time |
| Management | ~64 to 100 MB: a whole copy does not fit in a frame | A table shows one single step | None for players |
| Turn-based strategy | ~1 MB: at each order, and ~1,000 to 10,000 for one decision of the enemy | Nothing from a world only tried | Orders of a game, for players |
| Precise platformer | ~200 kB, put back in one frame, ~20 a minute | The death's sound goes on over the new try | States: a ghost, across versions; the presses too, to prove a time |
| Branching story | Facts, ~100 kB, at each chapter | A line cut by a choice | The choices, across versions |
| Stealth and systems | ~8 MB, whole and in motion, ~5 times a minute | What guards hear is not what is heard | As all |
| Life and making | An order's contrary, ~100 of them, rather than a copy | As all | None for players |

### Place and files

| Minute | "Down" | Positions in `f64` | Identities in files | Skeleton and curves | Units |
|---|---|---|---|---|---|
| **Every game** | One for all, its strength changed for one body; nothing pays for more | At no cost where a world is small | What a save names keeps its name in later versions | One set of names that every person has or maps onto | Metres, seconds, radians, written in the files |
| Realistic open world | As all | A city ~10 to 30 km across | ~10,000 things changed, among millions that are not | People of all sizes, a horse, hands on a wheel, faces | Newtons and kilograms for the car |
| Stylised action | An enemy held in the air, a dash without weight | As the open world | The party and what it opened | Four bodies, a giant, drawn mouths and held poses | A blow's openings in steps, or in seconds: to be chosen before the first animation |
| 2D game | Halved at the top of a jump | Whole numbers of pixels, held exactly | Rooms and what is opened in them | Images, or flat bones | The pixel or the tile, written in the file |
| Space opera | Of a planet, of a ship, of none | ~10¹² m, where `f64` steps by 0.1 mm; the rotation of a planet as fine | Companions who follow from place to place | As the open world | From the millimetre to the million kilometres |
| Turn-based story | As all | As all | Facts and lines, by names that a writer reads | Faces and mouths, monsters of any shape | As all |
| Painted party | As all | As all | The party | As stylised action | As all |
| Small horror | As all | As all | As all | A body seen from inside | As all |
| Massive online world | As all | A continent | Things that hundreds of thousands own, for ten years | Bodies made by players, clothes made later | As all |
| Competitive shooter | As all | As all | Players and thrown things in a match's file, read by later versions | One size of body for all: fair | As all |
| Co-op hosted | As all | As all | People who come back | Bodies pushed by motors at each joint | Forces that the hands can give |
| Fighting game | As all | As all | A move keeps its name when its figures are tuned again | Two unlike bodies in one hold | The step as the unit of time |
| Strategy of thousands | As all | A map ~5 km across | Units, small numbers sent often | Few bones | As all |
| Survival and building | As all | A world ~10 to 20 km across or without end | ~500,000 pieces, a few bytes each; provisional names; a building set twice | Clothes, tools, creatures | A grid for some pieces, none for others |
| Racing game | As all | A road ~20 km long | A car and its colours, sent to others | Drivers; doors and wheels as parts | Newtons, revolutions a minute |
| Driving simulation | As all | At 5 km, `f32` steps by 0.5 mm: a tyre feels it | Settings of a car, exchanged for years | Hands; suspension arms worked out, not animated | All of physics', and the maker's own shown |
| Management | As all | ~20 km across | A million, a few bytes each | Few bones; vehicles in parts | Money and people beside metres; whole numbers |
| Turn-based strategy | As all | As all | Units and cells | As the turn-based story | The cell and the turn |
| Precise platformer | Of a room, of a round world, changed in a step | As the 2D game, or as all | Rooms | A hero seen from every side | As the 2D game, or as all |
| Branching story | As all | As all | Facts, choices and lines, never used for another once written | Faces at the closest | As all |
| Stealth and systems | As all | As all | ~500 moved things | Guards carried | What burns, conducts, floats, in one table |
| Life and making | As all | A town | Objects of packs that come and go | One set of moves on every body that a slider makes | A grid, and between its lines |

## The time that each minute leaves

M7.0b writes its limits from this section, before its runs.

What is assumed, and to be corrected here first:

- A game's main thread has 70 % of a frame (*set*). Half of that is the simulation's, the rest the
  image's and the interface's: **~35 % of a frame**. One body run again alone takes half of this
  share, the present step the other. A whole world run again shares it equally between its steps and
  the present one, less ~0.1 ms to be put back.
- Loose bodies for the image alone are paid by the image's share, a tenth of a frame at most.
- A server draws nothing, and a step run beside the frames hinders none: **~75 % of the time between
  two steps**, on every core.
- A core of the handheld tier is ~half as fast as one of the Ryzen 7 5800X; the modest tier's are
  counted as its equals. The roadmap gives each tier a ratio for its GPU and none for its processor.
- A game alone fills one thread: work on every core is a margin, not a right.
- Steps run in the frame that they fall in, one after the other, as today.

The table gives each minute at the worst frame of the lowest machine that it is played on: 25 ms, on
the handheld tier, where nothing else is said. *Left for a step* is *worked out* from these shares,
over the steps that the fullest frame holds.

| Minute | Frame | Steps in the fullest frame | Left for a step | A copy | Put back | Run again in one frame |
|---|---|---|---|---|---|---|
| Realistic open world | 25 ms | 2 | 4.4 ms, of which ~0.44 for the fine car | ~8 MB, ~2 a minute | At a load | None |
| The same, at 120 frames a second (*set*) | 8.3 ms, modest and high tiers | 1 | 2.9 ms | The same | The same | None |
| Stylised action | 25 ms | 2 | 4.4 ms | ~2 MB, at each fight | ~1 s | None |
| 2D game | ~16.7 ms, minimal tier | 1 | 5.8 ms, a processor of 2015 | ~200 kB, at each room | ~1 s | None |
| Space opera | 25 ms | 2 | 4.4 ms | ~10 MB, landing included | At a load | None |
| Turn-based story, painted party, small horror | 25 ms | 2 | 4.4 ms | ~1 MB, at a fight or a pass | ~1 s | None |
| Massive online world, its server | 33 ms [13] | 1 | ~25 ms | What changed, ~1 a minute | After a fall | None |
| The same, a player's machine | 25 ms | 2 | 2.2 ms, and as much for what is run again | ~10 kB, at each step | At each correction | ~12 steps of one body: ~0.36 ms each |
| Competitive shooter, handheld | 16.7 ms (*set*) | 3 | 1 ms, and as much for what is run again | ~10 kB, at each step | At each correction | 13 steps of one body: ~0.22 ms each |
| Competitive shooter, modest tier | 6.9 ms (*set*) | 1 | 1.2 ms, and as much for what is run again | The same | The same | 13 steps of one body: ~0.09 ms each |
| Competitive shooter, its server | 7.8 ms [6] | 1 | 2.3 ms [6] | Ten poses, one step in four [6] or at each | At each shot | None |
| Co-op hosted, the host | 25 ms | 2 | 4.4 ms, what it sends included | ~10 MB, for one who comes in and for the next host | ~5 s, a host gone | None |
| Co-op hosted, the others | 25 ms | 2 | 2.2 ms, and as much for what is run again | ~10 kB, at each step | At each correction | ~10 steps of one body and its vehicle: ~0.44 ms each |
| Fighting game | 16.7 ms | 1, and 8 again | 0.63 ms, its copy included | ~100 kB, at each step | At each late input, in the frame | 8 steps [5], then the present one: 5.8 ms |
| Strategy of thousands | 16.7 ms | 1, each 45 ms [8] | 5.8 ms in the frame, ~33 ms beside it, 15 ms to catch up soon | ~10 MB, for one who joins, between two steps, beside the frames | At a load | None |
| Survival, its server | 50 ms [10] | 1 | ~37 ms | What changed, ~1 a minute | After a fall | None |
| Survival, a player's machine | 25 ms | 2 | 2.2 ms, and as much for what is run again | ~10 kB, at each step | At each correction | ~10 steps of one body: ~0.44 ms each |
| Racing game | 16.7 ms | 1, of 2 to 4 for each car | 5.8 ms for 20 cars | ~6 kB, 60 a second, ~30 s kept | At will, in ~2 frames | None, if every state is kept |
| Driving simulation | 8.3 ms, modest tier | 1 | 2.9 ms, half of it for ~217 steps of a car | ~1 MB, at each lap | ~1 s | None |
| Management, at ×3 | 16.7 ms, modest tier | 3 | 1.9 ms in the frame | ~64 to 100 MB, each ~5 min | At a load | None |
| Turn-based strategy | 16.7 ms | None | ~2 s for a decision, on every core | ~1 MB: ~0.1 ms, for thousands of tries | At each move taken back, in ~2 frames | What an order would do |
| Precise platformer | 4.2 ms, high tier, where 240 images are asked | 1 | 1.5 ms | ~200 kB, at each room | At each death, in one frame | None |
| Branching story | 25 ms | 2 | 4.4 ms | ~100 kB of facts, at each chapter | A chapter, ~2 s | None |
| Stealth and systems | 25 ms | 2 | 4.4 ms | ~8 MB, ~5 a minute | ~5 a minute, ~1 s | None |
| Life and making, at ×3 | 25 ms | 5 | 1.8 ms | ~2 MB, at a save | At a load | None |
| The same, at ×20 | 25 ms | 30, when a frame runs 8 at most | 0.3 ms | The same | The same | None |
| Any game, in a development build | 25 ms | 2 | As above | The whole, ~once a second, ~10 s kept; what changed, for a million things | At will, ~1 s | Up to 60 steps, ~1 s |

### The limits that come out

The tightest line for each thing that M7.0b measures. The last column is what to read beside a time
on the Ryzen 7 5800X; the measuring machine is another, whose [calibration](measurements.md#calibration-rx-9070-xt-and-ryzen-7-7800x3d) gives the ratios
([ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md)):
a time there passes once multiplied by its ratio, 1.66 for a new benchmark of the CPU.

| What | The minute that asks the most | Its time there | On the Ryzen 7 5800X |
|---|---|---|---|
| A step, a large world | Realistic open world, two in a frame | 4.4 ms | ~2.2 ms |
| A step, a million things | Management, at ×3, modest tier | 1.9 ms | ~1.9 ms |
| A step, while time runs faster | Life and making, at ×3 | 1.8 ms | ~0.9 ms |
| A step, a small world, its copy included | Fighting game | 0.63 ms | ~0.3 ms |
| Eight steps run again, then the present one, the world put back and the copies included | Fighting game | 5.8 ms | ~2.9 ms |
| One body run again alone, a step | Competitive shooter, modest tier, 13 in a frame | ~0.09 ms | ~0.09 ms |
| A copy, a small world, ~100 kB | Fighting game, nine in a frame, a tenth of each step | 0.06 ms | ~0.03 ms |
| A copy, ~1 MB, for one try among thousands | Turn-based strategy | ~0.1 ms, 10 GB a second | ~0.1 ms |
| A copy, a large world, ~8 MB | Realistic open world, a tenth of a frame: 25 ms on the handheld, 8.3 ms above it | 2.5 ms, 3.2 GB a second; 0.8 ms, 10 GB a second | 0.8 ms, out of its cache |
| A copy, a million things | Management | No frame holds it whole: ~6 to 10 ms at 10 GB a second | It must cost what changed |
| Put back, a small world | Fighting game, once in a frame | ~0.1 ms | ~0.05 ms |
| Put back, a large world | Stealth and systems, before anything is drawn | ~50 ms of its ~1 s | ~25 ms, out of its cache |
| Loose bodies for the image alone, a frame | Realistic open world | 2.5 ms; 0.8 ms at 120 frames a second | ~0.8 ms |
| One step of a car | Driving simulation: 1.45 ms for ~217 | ~7 µs | ~7 µs |
| The same, alone in its world | Realistic open world: 0.44 ms for 17 | ~26 µs | ~13 µs |
| Memory of the copies kept, in a shipped game | Turn-based strategy, ~30 orders | ~30 MB | The same |
| The same, in a development build | Realistic open world, ~10 s, one a second | ~80 MB; ~1 GB for management if whole: what changed | The same |

What the runs must settle or heed first:

- **1,000 is no multiple of 60.** A group that runs a whole number of times in a step of 1/60 s runs
  960 or 1,020 times a second; 400 becomes 360 or 420. Either the world's step changes, or the
  car's rate does.
- **A copy asks for memory, not for a core.** 8 MB read and 8 MB written fit in the last cache of
  the Ryzen 7 5800X, 32 MB, and in the measuring machine's, 96 MB [27]. They do not in the Steam
  Deck's, 4 MB, whose processor was measured at 25 GB a second from memory [26]. A copy that passes
  on a desk may miss there: measure one larger than the cache, and give its gigabytes a second.
- **A copy of a large world falls beside a step.** At 40 frames a second, one frame in two holds a
  single step: the copy belongs there.
- **×20 does not hold in steps.** 0.3 ms is a small world's step. A night is lived in steps that look
  at less, or the hour leaps.

## What the questions leave out

What the minutes ask and ADR-0345 does not list. M7.0c answered each on 2026-12-25, or said that a game
does without; *Today* is as M7.0a found it.
*Tried* marks what [M7.0b](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-7.md#m70b--the-trial) runs.

### Time

| Left out | The minutes that ask | Today, and why it matters | Answered |
|---|---|---|---|
| **A time of its own for one body**, *tried* | Stylised action | One speed for the whole game; [ADR-0107](adr/0107-the-execution-model.md) refuses shorter steps, so that a body at 0.2 of its speed takes one step in five, drawn between its own two. Physics libraries step a whole world by one duration. Whose time measures the hold and the force when a fast body strikes a slow one? Which time do its sounds, its timers and what it threw read? | [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md): whole steps, when its share adds up to one; the blow worked out by the engine, in a way not tried yet; the hold, in the time of the one held |
| **A step longer than a frame** | Strategy, management, the end of a turn | Steps run in the frame, before the drawing (`slime_app::Host::frame`). A step of 20 ms stops the image. May a step run beside the frames, while they read the last one finished? | [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md): allowed beside the frames; built at Stage 10a |
| **How late the picture is** | Shooter, platformer, 2D, fighting, stylised action | Drawing between the last two steps shows the hero up to a whole step late: 16.7 ms at 60 a second, when a shooter's whole answer must take 6.9. Faster steps, a hero drawn ahead of the rest, or a camera that reads the input itself | [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md): what the player drives at the present |
| **What leaves a step for a device** | Driving simulation, racing | Sub-steps run in a burst, inside a frame; a wheel wants its force 333 to 400 times a second, evenly. Who keeps the pace, and how late is the force? | [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md): a series with its times; the device's thread keeps the pace; how late, M7.14 measures |
| **Time that passes without steps** | Survival, life and making, management | A region asleep for a week. What is due at a known step waits for it at no cost; what would have happened is worked out at once | [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md): what is due says when; the hour leaps, the game works out the rest |
| **The hour is not the count of steps** | Survival, open world, life and making | A night slept through: the hour leaps in a world awake. A save says whether a thing is due at an hour or at a step | [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md): a value of the world |
| **A duration in a file: seconds, or steps?** | Stylised action, fighting, platformer | A blow open for four steps lasts 67 ms at 60 steps a second, 80 ms at 50. To be chosen before the first animation is written with its blow, and before the car's rate changes the step | [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md): seconds, rounded once |
| **A step that waits for the image** | Turn-based story, branching story | The length of what is shown comes from data, so that a run without a window takes the same steps; a press in time with a blow is part of it | [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md): by a duration known from the data |

### The world and its copies

| Left out | The minutes that ask | Today, and why it matters | Answered |
|---|---|---|---|
| **A part of the world taken back alone**, *tried* | Shooter, co-op, massive online, survival | The question speaks of a copy of the world. Online, a player's own body is run again 6 to 13 steps, with what it fired or built ahead of the server, over things that must stand where they stood at each of these steps. A server puts poses and doors back between two steps, for one shot | [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md): one body run again among the poses kept of the others; what it fired or built, and a server's doors and poses, are Stage 10b's |
| **What is simulated for the image alone**, *tried* | Every game with loose bodies | Casings, rubble and the fallen strike the walls; no rule reads them, and a tier has more of them than another. In the copied world, they weigh on each copy and give each tier its own hash; out of it, the library runs a second time against the same walls. Smoke that hides someone is not among them: the game draws the line | [ADR-0369](adr/0369-jolt-for-physics-behind-the-engines-own-layer.md): a second world of physics |
| **What a step must never read** | Stealth, small horror, life and making | The light drawn, the pixels seen, the sound that comes out, a tier's settings: they differ from one GPU to another. How lit a place is, or whether a door is in sight, is worked out by the simulation. The roadmap has the light read by the AI at Stage 9a | [ADR-0364](adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md): listed, and checked with two tiers' settings |
| **What lives outside the world** | Fighting, stealth, every restore | A physics library's contacts, a game's own fields beside its world (`slime_app::Simulation`). ADR-0121 lets them be, if they can be made again; run again after a restore, a step that makes them otherwise gives another result | [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md): in the world, or registered as state |
| **Everything saved at one step** | Survival, massive online, co-op, open world | A save by region, written while the game runs, must hold regions, bags and people as they stood at one same step. Otherwise a fall doubles or loses what passed between two of them. A death written at once, or a region put back alone, is of another step: what passed between them then? | [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md): parts of one step; a part written or put back alone is told to the game, which decides |
| **Motion in a save** | Stealth, space opera | No file holds a physics library's own state. Speeds, a fire's cells, a guard's suspicion are then the engine's or the game's, and saved | [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md): the engine's or the game's values, never the library's |
| **A thing that changes its grain** | Open world, life and making, management | A simple car becomes the fine one at 100 km/h, a passer-by becomes someone. The same name, the same speed, between two steps, both ways | [ADR-0365](adr/0365-systems-in-the-order-written-each-loop-on-every-core.md): the same identity, place and speed, within one step |
| **Several worlds at once** | Turn-based strategy, branching story, shooter | Thousands of copies tried on every core: nothing shared by the whole process, other dice than the real ones, and an end after a count of tries, never after a time. Or a past world shown to one who died, while the present one goes on unseen: a sound then bears its world and its step (`slime_app::Host` owns one world) | [ADR-0364](adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md): a run is a value |
| **One pose that follows another** | Open world, co-op, fighting | The rider after the horse, which follows the ground; someone on a truck; two bodies in one hold. In one step, in an order that is told | [ADR-0365](adr/0365-systems-in-the-order-written-each-loop-on-every-core.md): after physics, from parent to child |

### Machines and recordings

| Left out | The minutes that ask | Today, and why it matters | Answered |
|---|---|---|---|
| **The machine that is late** | Strategy, fighting, every server | A frame runs eight steps at most and drops the rest. Where several machines share one world, no step may be dropped: the others wait, it catches up, or time slows for all | [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md): drops steps when it plays alone; where every machine runs the whole simulation, the others wait; a server never does |
| **An input that did not come** | Shooter, survival, co-op, massive online | *Nothing came* is not *nothing pressed*. A server goes on without waiting: it guesses, and the guess stays [24]. The step keeps what it used; two inputs that come at once each find their step; a player's machine runs a little ahead, its pace set by the network and apart from the game's speed | [ADR-0364](adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md): the step keeps what it used, guessed or not; [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md): how far a player's machine runs ahead is Stage 10b's |
| **Two lengths of step for one body** | Massive online, survival | The server makes 20 or 30 steps a second, the player's machine 60. Two short steps do not give what a long one gives [24]: corrections come without a fault | [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md): declined: one length on every machine, less looked at in each |
| **The same bits for a part of a game** | Survival, massive online, large worlds | The arithmetic is asked for a whole game. Ground made from a seed on each machine must be the same on every system, though the rest of the game may differ; a save says which version made it | [ADR-0366](adr/0366-the-same-bits-on-every-system-by-default.md): every game, whole; [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md) freezes a generator by version |
| **What else enters a step** | All, online and replayed | A recording of inputs alone does not replay a street that arrived, a speed that changed, a command, where the player looked, a map of ways made again after a wall fell. Each enters at a step, and is recorded | [ADR-0364](adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md): inputs, commands and arrivals, numbered; [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md) records them |
| **What should not have been shown** | Fighting, co-op, shooter | The question asks that nothing plays twice. A step run again can also undo the cause: the sound and the vibration stop, the flash goes; and a body put elsewhere glides there on the image | [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md): an event whose cause is undone stops; [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md): the image glides |
| **A recording that proves** | Platformer, 2D, racing, driving simulation | A ghost kept as states can be written by hand. A time that others compare is proven by its presses, run again on the same build, on another system than the player's | [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md): inputs, on the version that made it, any system |
| **A replay that players keep, too heavy as states** | Strategy, turn-based strategy, fighting | ADR-0345 keeps states for players, inputs for tests. Half an hour of strategy is ~2.4 GB as states, ~1.4 MB as orders that only the same version plays. Few states with orders between, or a replay that says it has expired | [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md): inputs, with a warning on another version; or turned into poses |

### Figures

| Left out | The minutes that ask | Today, and why it matters | Answered |
|---|---|---|---|
| **Turning a planet** | Space opera | Positions are `f64`, rotations `f32`: 6,400 km from the centre of something that turns, a thing placed upon it jumps by up to 0.5 m; at 50 km, by 4 mm (*worked out*) | [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md): declined: the sky turns |
| **What the quality bar lacks** | 2D, stylised, all | No frame nor *input to present* is set for the minimal tier, a 2D game or a stylised one, nor a processor's ratio for a tier. *A game's frames, kept even* names loading, not saving | [ADR-0372](adr/0372-the-figures-of-physics-sound-and-animation-and-of-light-games.md): frames set. Still open: their *input to present*, a tier's processor's ratio, and saving beside loading |

## What later stages should read here

A stage serves these, in few words; the minutes say more.

- **Stage 9b.** Going back to a chapter is a matter of facts kept across versions, not of steps. A
  timed choice asks that every answer be read ahead.
- **Stage 10a.** At 50 MB/s, a landing that hides 4 GB lasts 80 s. The people of a street left are
  found again. A building set twice bears new names, its inner links kept.
- **Stage 10b.** Coming into a game in progress, and a host that vanishes, ask the same whole state;
  the next host holds it beforehand. Where orders alone are sent, one who joins catches up at full
  speed. Time slowed for a crowd is a choice that a game makes.

## What no stage serves

Nothing is left. The minutes, then their review, found eight needs that no stage named; the owner
placed each on 2026-12-24
([ADR-0352](adr/0352-the-needs-that-no-stage-served-found-by-the-minutes-of-play.md)): shapes made
in play, players' creations sent, bodywork that bends, a driving simulation's equipment, paths for
thousands, a time and a pull for each body, the world's hour, times proven.

Found by a later reading, a need goes to the owner the same way, one at a time.

## Sources

Read on 2026-12-24. They describe other games: they tell what is possible or usual, never what the
engine does. This repository names no game here, so that an address that names one, by its words, its
number in a store or its page, is left out; what is said and its date find it. *Notes* are those that
a game publishes with its updates.

1. A driving simulation, its notes: 400 steps a second (2021-11), the wheel read at 333
   (2019-09).
2. The one that followed it, its notes: dampers at 1,000 steps a second (2025-09).
3. Another driving simulation, its notes: the wheel's force at 360 a second.
4. A simulation of vehicles, its notes: the wheel's force from up to 2,000 a second back to 400.
5. A talk on a fighting game's network, at a conference of game developers, 2018: up to eight steps
   run again within 16 ms.
6. A competitive shooter's developer, on its servers of 128 steps a second, 2020-08-31: 2.3 ms for a
   match, poses worked out one step in four.
7. An engine's developer documentation, on the network of its shooters: 20 updates a second and others
   shown 100 ms late, unless set otherwise; one second of positions kept.
8. The documentation of a strategy game's protocol: 22.4 steps a second.
9. An article on a strategy game's network, 2001-03-22: turns of about 200 ms, orders played two turns
   later.
10. A world of blocks, its wiki: 20 steps a second; what a fall between two regions' writing doubles.
11. A game of factories, its developer: 10 steps a second at the slowest speed.
12. Another game of factories, its developer, 2022-09-23: 60 steps a second aimed at.
13. A cloud vendor, on an online world that ran on it, 2022.
14. An online world's developer, 2011: time slowed for all under a crowd, down to a tenth.
15. A talk on a game's crowds, at the same conference, 2015.
16. A precise platformer's published source code; its author, on positions held as whole numbers.
17. The developer of a game where everything breaks, on playing it with others, 2026-03-13.
18. A research paper on learned physical characters, 2019, one thread of a processor of 2014:
    <https://theorangeduck.com/media/uploads/other_stuff/DReCon.pdf>.
19. A realistic open world, its notes, 2020-12-23.
20. A simulation of vehicles, its documentation: its state sent over UDP to dashboards and moving
    seats.
21. A strategy game of people and dynasties, its notes, 2022-03-22 and 2025-10-15.
22. A game of cities, its notes.
23. A writer on fighting games, 2017-05-17:
    <https://critpoints.net/2017/05/17/hitstophitfreezehitlaghitpausehitshit/>.
24. The developer of [6], on its network: one update of delay aimed at, 20 ms felt, a missing input
    guessed and kept, two short steps that differ from a long one.
25. A study of a racing game's replays: the presses saved with the race, and run again to validate it.
26. Measures of the Steam Deck's processor, 2023-03-05:
    <https://chipsandcheese.com/p/van-gogh-amds-steam-deck-apu>.
27. An encyclopedia, on the last caches of the Ryzen 7 5800X and 7800X3D:
    <https://en.wikipedia.org/wiki/Zen_3>, <https://en.wikipedia.org/wiki/Zen_4>.
