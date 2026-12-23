# Finding a shot from either flipper

**For the upper right, shoot between the cyan bumper and the pink plates.** From a left catch, flip between the blue mark and the purple tip. From a right catch, flip just past red. For all three red plates in one shot, shoot the blue ramp and hold both flippers during the climb.

[See the shot from the left](corner.webp) · [Compare the ramp shot](shot-map.webp) · [See the low-fuel cue](refuel.webp) · [Choose a return](../README.md#choose-a-return)

## Aiming at the right bank

Release a settled ball, then flip the same arm again. Keep the shooting arm raised and add the other one after the hit if the catch changes sides. Timings are rounded to the nearest millisecond.

| From | Flip after release | Direct hit, in order | Catch, in order |
| --- | --- | --- | --- |
| Left | 608, 617, 625 ms | Top, middle, bottom red | Right, left, right |
| Left | 633, 642, 650 ms | Top, middle, bottom pink | Right on all three |
| Right | 375, 383, 392 ms | Bottom, middle, top pink | Right, right, left |
| Right | 400, 408 ms | Bottom, middle red | Left on both |

Individual plates take precision. The wider ramp shot works at 517–558 ms from either side. Hold both flippers during the climb for a sweep of all three red plates and a left catch. It also refills the tank. A nudge or a moving return changes the shot.

## Refueling

**Release a settled catch and flip again on blue.** From either flipper the center ramp pays at the green spinner. If the ball falls back, catch on the side marked by the gold arrows and try again.

The earlier layout at `0ea0136` let a good climb sail past the fuel strip. Getting a full refill could take a second input to change the return. The spinner now uses the crest crossing that already awards the made ramp. The gate changes the return path. It awards nothing on its own.

| What you see | What happens |
| --- | --- |
| The ball rolls back below the spinner | No ramp or fuel award. |
| The ball clears the spinner | The clock fills immediately. You can change the exit afterward. There is no extra scoring switch or mission flag turn. |
| Fuel expires | The active mission ends. Select a fresh mission and the next made ramp can refill and start it. |

The six small switches above Orbit now meet edge to edge and give top-ups in either direction. The bonus lane and the three top green targets can still fill the tank. These switches have no competing fuel label or pulse. At 11 seconds the blue ramp gets green arrows and the shot map opens on the refill. The two small orange flags are the spin targets for Cosmic Plague.

## Which shots opened up

| From a settled catch | Before the new inlanes at `41d868a` | Current |
| --- | ---: | ---: |
| Direct from at least one side | 36 | 37 |
| Direct from both sides | 25 | 24 |
| Reachable from each side, including follow-ups | 46 | 52 |
| Reachable by at least one route | 59 of 59 | 59 of 59 |
| At least five consecutive timings with the same controls | 44 | 43 |
| Only isolated single-tick timings | 2 | 3 |

**How forgiving are the shots?** Five consecutive timings let a player aiming at the middle be a frame early or late at 60 Hz. That includes the center ramp from either side. Of the 43 contacts with this margin, nine have it on a direct shot. Banks and returns provide the rest. Pocket 3, the top Destination plate and the left outlane have only single-tick windows in this sweep.

For this comparison, join consecutive direct and follow-up timings when the same flipper stays raised. Keep each tap or gate choice separate. For example, the left orange flag spins directly on ticks 46–51 from a left catch and on a deflection at tick 45. All seven timings use the same controls.

- **Black hole** moved out from the outer lane to the opening beneath the blue bank. Flip at about 433 ms on the left or 592 ms on the right. This is a precision shot. Widening the opening into the multiplier return would collect balls headed for the left flipper.
- **Launch lanes** below the cyan bumper register the ball going either way. From a right catch, 450, 467 and 483 ms reach the right, center and left switches respectively. The leftmost switch can lead to an outlane. For a safer path to it, shoot blue and hold both flippers for the red exit.
- **Space Warp** is the pink star just left of the ramp. A straight pass works from both sides. The switch used to require a return across the lower field.
- **Middle and far upper lanes** are a tap off the green tip on the right. Leave both arms down until the ball leaves Orbit, then catch right. Holding right alone keeps the usual path through the near lane and bumpers.
- **Left hazards** are a tap off the purple tip on the left. Leave both arms down through the gate, then catch left. The bank shot also reaches the two-thirds fuel switch. This switch and the far upper lane were the two gaps at `0ea0136`.

## How to read the table

The in-game map shows 32 examples. This table lists every scoring location on the playfield, including banks where several plates share a rule. It covers eight named shots, 31 scoring fixtures and 20 flat switches. The six [plunger skill switches](../crates/pinball-core/tests/scoring.rs) have their own test because the ball passes them before it reaches either flipper.

Numbers are **simulation ticks between releasing a settled catch and pressing the same flipper again**. One tick is 1/120 second. For example, 62–67 is about 517–558 ms. A moving return has different timing. Start on the gold ring and learn the feel of the release. A single tick in this table is a narrow opportunity, especially on a phone.

- **Direct** means the ball reaches the feature before another solid scoring hit, a detected turn or a rollback. It can pass over a switch first.
- **Follow-up** includes banks, descents and controlled exits. A bare number uses the original arm held up. **Tap** means release after the flip and keep both arms down through the gate. **Left**, **right** or **both** show the arms raised for a particular exit.
- A blank cell means that this sweep found no route of that kind. It does not rule out moving shots, nudges, different target states or multiple shots. A listed contact can be part of a longer chain and does not guarantee a safe catch.

| Contact | Left direct | Right direct | Left follow-up | Right follow-up |
| --- | --- | --- | --- | --- |
| Launch ramp and fuel spinner | 62–67 | 62–67 |  |  |
| Hyperspace | 79–84 |  | 86 |  |
| Black hole | 51–52 | 71 | 70, 88 |  |
| Yellow wormhole | 40–41 |  |  |  |
| Red wormhole |  | 40–41 |  |  |
| Green wormhole | 45 | 78 |  |  |
| Gravity Well | 63–69 | 63–69 | 39, 61–62 | 39, 47, 51, 53, 59, 61–62, 88 |
| Orbit |  | 79–84 |  |  |
| Attack bumper at x=275 | 68–69 | 55 | 57, 72–76, 78 | 79–84, 87 |
| Attack bumper at x=214 |  |  | 57, 68, 74 / both 62–67 | 79–84, 87 / both 62–67 |
| Attack bumper at x=234 |  | 56–58 | 54, 57, 68–70 / left 62–67 / both 62–67 | 55, 87 / left 62–67 / both 62–67 |
| Satellite bumper |  |  | 54, 70 / left 62–67 / both 62–67 | 73, 79–84, 87 / left 62–67 / both 62–67 |
| Launch bumper | 70–72 | 50–54 | 54, 57, 68–69, 76–77, 87 / left 62–67 | 47, 68, 79–84, 87 / left 62–67 |
| Left slingshot | 7–35 | 86–89 | 36, 46, 56, 71, 77 / both 62–67 | 55, 58, 69, 72, 75, 77 / both 62–67 |
| Right slingshot | 86–89 | 7–35 | 50, 54, 57, 60, 76–77 | 36, 48–50, 57–58, 69, 74, 79–84, 88 |
| Left hazards, Top |  |  | tap 79–84, 86 | 54, 77, 85 / left 79–84 / both 79–84 |
| Left hazards, Middle |  |  | tap 79–84, 86 | 54, 72, 76, 85 |
| Left hazards, Bottom |  |  | 53 / tap 79–84, 86 | 72, 85–86 |
| Right hazards, Top | 73 |  | 57, 69, 85 / both 62–67 | both 62–67 |
| Right hazards, Middle | 74 | 49 | 57, 76, 85 / both 62–67 | both 62–67 |
| Right hazards, Bottom | 75 | 48 | 57, 68–69, 76, 85 / both 62–67 | 56, 79–84, 87 / both 62–67 |
| Mission, Top |  |  | 54 / left 62–67 | 70, 73, 86 / left 62–67, 79–84 / both 79–84 |
| Mission, Middle |  | 73 | 55 / left 62–67 | 70, 86 / left 62–67 |
| Mission, Bottom | 47–50 | 74–76 | left 62–67 | 87 / left 62–67 |
| Fuel, left |  |  | both 62–67 | tap 79–84 / both 62–67 |
| Fuel, center |  |  | 68, 74 | tap 79–84 |
| Fuel, right |  |  | 68, 74 | 58, 87 / tap 79–84 |
| Booster, Top | 76 | 47 | 73 | 55–56, 58, 79–84, 87 |
| Booster, Middle | 77 | 46 |  | 47, 50, 55, 79–84, 87–88 |
| Booster, Bottom | 78 | 45 | 72, 76 | 56, 79–84 |
| Medal, left | 58–59 |  | 55, 70 | 68, 87 |
| Medal, center | 60 |  | 55 / left 62–67 | left 62–67 |
| Medal, right |  | 59–60 | 54, 57, 69, 73, 78 / left 62–67 | 58, 87 / left 62–67 |
| Multiplier, left |  |  | 55 | left 79–84 / both 79–84 |
| Multiplier, center |  |  |  | left 79–84 / both 79–84 |
| Multiplier, right |  |  | 54, 70 / left 62–67 | left 62–67, 79–84 / both 79–84 |
| Destination, Top | 53 |  | 70 | 58, 73, 87 |
| Destination, Middle | 54 |  | 51–52, 70, 88 | 71, 73, 87 |
| Destination, Bottom | 55–57 | 68–70 |  | 73, 87 |
| Upper lane, left |  |  |  | 79–84 |
| Upper lane, center |  |  | 74 | tap 79–84 |
| Upper lane, right |  |  | 57, 69, 72–73, 76 | 58, 87 / tap 79–84 |
| Launch lane, left | 68 | 58–59 | 60 / both 62–67 | both 62–67 |
| Launch lane, center | 69–70 | 55–57 | 54, 71, 74, 77 | 60 |
| Launch lane, right | 71–72 | 51–54 | 78, 87 | 59 |
| Left inlane |  |  | 36–38, 48, 79–84, 86 / left 62–67 | 77, 89–90 / tap 63–67 / left 62–67 |
| Right inlane |  |  | 62–67, 75, 78, 85, 89–90 | 36–38, 62–68 / tap 79–84 |
| Left outlane |  |  | 39 | 53, 88 |
| Right outlane |  |  | 57, 59, 72 | 39, 51, 58–60 |
| Bonus lane |  |  | 71 / right 79–84, 86 / both 62–67, 79–84, 86 | both 62–67 |
| Space Warp | 55–58 | 69–71 |  | 53, 73 |
| Fuel strip 6/6 |  |  | right 79–84, 86 / both 79–84, 86 |  |
| Fuel strip 5/6 |  |  | left 62–67 | 72, 86 / left 62–67 |
| Fuel strip 4/6 |  | 78 | 53 / tap 79–84, 86 | 86 |
| Fuel strip 3/6 | 45–46 | 77 | 48 | 69, 78 |
| Fuel strip 2/6 | 47–49 | 75–76 |  | 87 |
| Fuel strip 1/6 | 50–52 | 73–74 | 49 |  |
| Right flag | 77–82 | 44–51 | 54, 73, 87 | 57 |
| Left flag | 46–51 | 75–78 | 39, 45 | 53, 87–88 |

## How the shots were tested

`mise run test-traces` runs this sweep with `--check`. If a layout change cuts off the last route to a contact, the check names it. The normal report prints all windows, including any empty rows, for comparison.

Run `cargo run --release --locked -p pinball-core --example targets` to print the table. The [sweep](../crates/pinball-core/examples/targets.rs) launches into a catch, checks that the ball is stationary and tries all 120 delays in the next second on each arm. It holds the shooting arm or releases it 12 ticks after the flip. On a rail it can select the exit 54 ticks after the flip. The Gravity Well uses a separate setup with five made Hyperspace shots. Each sample stops on return to the flippers, recovery, drain or six seconds of flight. There are no nudges or position edits.

The scanner separates the two flags, two slings and three attack bumpers by the closest matching fixture when a contact is reported. Its direct classification uses the first reported solid hit, sign changes in travel and the rollback state. It is a practical timing guide. Only the ball simulation decides a score.

The [shot tests](../crates/pinball-core/tests/shots/targets.rs) cover each direct red and pink shot and its catch, both outside taps at every tick from 79 through 84, the three launch lanes, the two-way star, Black Hole, and the fuel award before any return gate. [Mission replays](../crates/pinball-core/tests/cadence/routes.rs) include a 75-spin route with eight right shots at tick 46 and the star at 70, a 25-rebound run with a refill after the first 16 and a final ramp, and two separate climbs for Maelstrom’s consecutive fuel and ramp objectives.

## What changed in play

The [opening diagnostic](../crates/pinball-core/examples/openings.rs) plays the first ball for up to a minute. Both versions used the same starting pulls, controller and seeds. The controller reacts to the ball, so different bounces can lead to different presses. Results describe these simulations. A player's timing will vary.

**The ball can roll straight onto the flipper.** The [inlane tests](../crates/pinball-core/tests/physics/inlanes.rs) follow a left Hyperspace return and a right ramp return. The ball stays tangent to the guide and lowered arm across the pivot. Both feeds allow a moving shot or a stationary catch. The [approach count](../crates/pinball-core/examples/openings/balance.rs) includes balls rolling into reach from the side as well as balls coming down from above. The baseline uses the same counting method.

A free shot into the upper right counts once per press if the ball reaches the rightmost quarter of the bed above the top quarter line. Banks and pop rebounds count. The [counter](../crates/pinball-core/examples/openings/routes.rs) excludes the initial plunge, rail and pocket rides, their exits and automatic lifts. One shot may hit several plates.

| Measure over 9,361 starts | Before at `41d868a` | Current |
| --- | ---: | ---: |
| Balls with a shot into the upper right | 7,679 (82.0%) | 7,599 (81.2%) |
| Shots into the upper right | 18,907 | 18,931 |
| Red plate hits after a flip | 26,385 | 25,103 |
| Automatic lifts of a stuck ball | 0 | 0 |
| First-ball minutes | 7,208.37 | 7,063.27 |
| Time on rails or in pockets | 10.23% | 9.68% |
| Numbered pockets per minute | 1.27 | 1.36 |
| Repeated rail scores per minute | 0.29 | 0.23 |
| Bumper contacts per minute | 18.92 | 18.66 |
| Median free climb above the pivot, table units | 273.3 | 277.0 |
| Climbs to the top third | 72,522 of 198,796 | 68,170 of 179,827 |
| Approaches to the right flipper | 49.6% | 48.1% |
| Open-field approaches to the right | 51.2% | 50.6% |
| Approaches to the right after the ramp | 61.1% | 62.2% |
| Presses on the right | 50.0% | 48.6% |
| Balls with 10 or more presses on one side in a row | 340 | 519 |
| Balls reaching zero fuel at least once | 279 (3.0%) | 251 (2.7%) |
| Low or empty tanks full on the exact crest tick | 717 of 717 | 641 of 641 |
| Made ramps that increased the displayed clock | 16,121 of 16,405 | 14,144 of 14,503 |
| Ordinary Cadet missions started / advanced / won | 5,031 / 3,298 / 1,117 | 4,879 / 3,298 / 1,015 |
| Drains within 2.75 seconds of starting a mission | 7 | 14 |

**Full power.** Of 1,177 starts with the plunger fully drawn and both flippers down, 1,005 balls reached the upper right after a flip, down from 1,074. The first catch still favors the right. After that, open-field approaches split 50.1% right and 49.9% left. Both hands played within five presses on 1,154 of the 1,172 balls that reached five. The right share of all presses went from 52.7% to 48.3%. Long same-side runs fell from 60 to 55.

**Repeated timing.** With the same flip height on every return, 556 of 2,601 balls had ten or more presses on one side, down from 671. With varied timing the same measure increased from 3.6% to 5.5%. The script presses whenever the ball is descending in reach, so a press can miss. For a deliberate change of side, tap the blue mark from a right catch and keep both flippers down until the ball exits to the left.

**Fuel.** The spinner restarts the clock at 33 seconds even if the display already reads 33. The low-fuel counts use at most 11 seconds showing before the scoring tick and exclude rollbacks. Full-power and fixed-height runs filled 87 of 87 and 124 of 124 low tanks respectively.

Run `cargo run --release --locked -p pinball-core --example openings -- --routes` for the route totals. Use `--full`, `--steady` or `--aimed` in place of `--routes` for full launches, repeat timing or independent delays on aimed shots. Omit the final two arguments for mission outcomes.

## Design references

The mirrored slingshots, single return on each side and paired outlanes follow the [traditional lower playfield layout](https://www.kineticist.com/news/understanding-the-italian-bottom). The [flipper alignment discussion](https://pinside.com/pinball/forum/topic/what-is-the-proper-angle-orientation-of-a-flipper) describes using the return guide to line up the resting flipper. Here the guide and arm share the same slope, about 21.4 degrees.

The [Attack from Mars rules](https://pinball.org/rules/attackfrommars2.html) distinguish entering the left ramp from reaching the switch at its top. In [Foo Fighters, New York mode](https://pinside.com/pinball/machine/foo-fighters-le/details), a spinner hit during the build lockout can add three seconds. Ion Harbor combines a visible spinner with one full refill on a completed climb. The [Mission Pinball Framework layout guide](https://missionpinball.org/latest/physical_building/layout_considerations/) recommends checking the width of shot paths and giving players a controllable orbit return. That informed the separate checks for direct shots, banked contacts and catches.
