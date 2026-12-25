# Jackson's Waterslide World: game brief

A Christmas present for the author's little cousin Jackson. A waterslide racer in the browser in the spirit of
Aquapark.io, with blocky toy characters, played with one finger or the arrow keys. It has to be instantly readable and
fun for a young kid, look lovely, and hold 60 fps on a cheap phone.

## Pillars

1. **You can't lose.** No death, no falling off, no fail screen. Mistakes cost a little speed and make something funny
   happen.
2. **Everything reacts.** Nothing on screen is static: characters flap, props burst, water splashes, buttons wobble.
3. **Always something coming.** Every three to five seconds there is a decision or a treat: stars, a slow rider to
   dodge, a stack to smash, a booster, a fork, a jump.
4. **Reads at a glance.** Big shapes, bright clean colours, a clear road ahead.

## The race

- The camera sits behind and above the rider, looking down the slide, as in Aquapark.io.
- The slide is a **red** half pipe held up by **grey steel pillars**, in every level. This is the author's pick: themes
  change the sky, sea and scenery, never the slide's red or the pillars' grey.
- The controller is a sphere rolling in the trough. It speeds up downhill, swings up the walls in bends, and steers
  left and right. The character lies on its stomach on that sphere, head first, limbs trailing with secondary motion.
- **Jumps**: a ramp throws the rider off the end of one stretch and down to the next. In the air the character is a
  full loose ragdoll, and so are the riders launched alongside, all flapping. Landing is always guided back on to the
  slide.
- **Forks**: the slide widens and splits into two or three troughs that meet again later. Each has a flavour shown on
  its arch: more stars, boosters, a big jump, or stacks to smash. None is wrong, and none loses.
- **Stars** spin over the slide in lines, waves and arcs through jumps.
- **Smash stacks**: crates, beach balls, rubber ducks, rings, pins, barrels, balloons and presents that burst apart and
  tumble down the slide.
- **Other riders**: five rivals who race, for a place out of six, and slow riders in rubber rings to steer round.
  Hitting one bonks them into a tumble and costs a little speed. A close pass is a dodge and pays a small reward.
- **The end**: the last ramp throws everyone into a lagoon ringed with floats and a cheering crowd, with a huge splash.
- A run lasts 50 to 75 seconds. Levels go on forever: the level number seeds the slide, and each is a little longer and
  busier than the last.

## After the race

1. Place and stars count up. Placing first, second or third adds bonus stars.
2. **Double your stars**: one maths problem with big answer buttons. Right doubles the stars with a celebration. Wrong
   shows the right answer kindly and the player keeps what they earned. Difficulty is Easy, Medium or Hard in the
   settings and creeps up with right answers.
3. NEXT SLIDE, REPLAY or HOME.

## Characters

Blocky toy people: six parts, 5 studs tall, boxes with slightly rounded edges, smooth plastic, simple flat faces. The
proportions in `src/character/rig.rs` do not change. Limbs are rigid and turn only at the shoulder, hip and neck;
that stiffness is the charm. Our own faces and clothes, never copies of Roblox's items, logos or names.

The wardrobe has faces, hair, hats, shirts, pants, shoes, back items and trails. **Everything can be recoloured, free,
always.** Some items cost stars. Everyone starts with enough to feel spoiled.

## Look

The UI is Car Hunters': `D:\Documents\Unity\car-hunter`, `Assets/UI/Theme.uss` and `Assets/Hunt/UI/`. White pressable
faces with a lip and an ink edge, an orange main action, ink sheets, Lilita One for the game's voice and Rubik for
reading, and springs on everything. The logo is built as Car Hunters' is: sticker letters with a white backing and a
dark outline that drop in, bob, lean at the pointer and jump when tapped. This game's own logo reads JACKSON'S over
WATERSLIDE WORLD.

The world is a clean, sunny toy water park high over a turquoise sea. Saturated but not harsh, soft shadows, hazy
distance, glossy wet plastic.

## Screens

- Any aspect ratio and any phone rotation, from a tall phone to an ultrawide monitor, including notches.
- Keyboard, mouse and touch at once, with no mode to pick.
- Title: the logo, PLAY, CUSTOMIZE and SETTINGS, with the player's own character alive on a stage beside them.
