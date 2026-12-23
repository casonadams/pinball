# Finding a shot from either flipper

**For the upper right, shoot between the cyan bumper and the pink plates.** From a left catch, flip between the blue mark and the purple tip. From a right catch, flip just past red. For all three red plates in one shot, shoot the blue ramp and hold both flippers during the climb.

[See the shot from the left](corner.webp) · [Compare the ramp shot](shot-map.webp) · [See the low-fuel cue](refuel.webp) · [Choose a return](../README.md#choose-a-return)

## Aiming at the right bank

Release a settled ball, then flip the same arm again. Keep the shooting arm raised and add the other one after the hit if the catch changes sides. Timings are rounded to the nearest millisecond.

| From | Flip after release | Direct hit, in order | Catch, in order |
| --- | --- | --- | --- |
| Left | 533, 542, 550 ms | Top, middle, bottom red | Right, right, left |
| Left | 558, 567, 575 ms | Top, middle, bottom pink | Right, right, left |
| Right | 292, 300, 308 ms | Bottom, middle, top pink | Right on all three |
| Right | 317 or 325 ms | Bottom red | Left on either |

Individual plates take precision. The wider ramp shot works at 450–483 ms from either side and gives a left catch with both flippers held. It also refills the tank. A nudge or a moving return changes the shot.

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

| From a settled catch | Before the spinner at `0ea0136` | Before the new arch at `139af38` | Current |
| --- | ---: | ---: | ---: |
| Direct from at least one side | 25 | 30 | 36 |
| Direct from both sides | 16 | 21 | 25 |
| Reachable from each side, including follow-ups | 41 | 43 | 46 |
| Reachable by at least one route | 57 of 59 | 59 of 59 | 59 of 59 |
| At least five consecutive timings with the same controls | 35 | 44 | 44 |
| Only isolated single-tick timings | 13 | 5 | 2 |

**How forgiving are the shots?** Five consecutive timings let a player aiming at the middle be a frame early or late at 60 Hz. That includes the center ramp from either side. Of the 44 contacts with this margin, 11 have it on a direct shot. Banks and returns provide the rest. The narrowest are the top Destination plate and the left outlane. Neither is required for a full tank.

For this comparison, join consecutive direct and follow-up timings when the same flipper stays raised. Keep each tap or gate choice separate. For example, a left flip at tick 35 reaches the green pocket directly and 36 reaches it on a deflection. The same input works at both timings.

- **Black hole** moved out from the outer lane to the opening beneath the blue bank. Flip at about 350 ms on the left or 517 ms on the right. This is a precision shot. Widening the opening into the multiplier return would collect balls headed for the left flipper.
- **Launch lanes** below the cyan bumper now register the ball going either way. From a right catch, 350, 392 and 425 ms reach the right, center and left switches respectively. The rollovers leave the ball free to reach the next feature.
- **Space Warp** is the pink star just left of the ramp. A straight pass works from both sides. The switch used to require a return across the lower field.
- **Middle and far upper lanes** are a tap off the green tip on the right. Leave both arms down until the ball leaves Orbit, then catch right. Holding right alone keeps the usual path through the near lane and bumpers.
- **Left hazards** are a tap off the purple tip on the left. Leave both arms down through the gate, then catch left. The bank shot also reaches the two-thirds fuel switch. This switch and the far upper lane were the two gaps at `0ea0136`.

## How to read the table

The in-game map shows 32 examples. This table lists every scoring location on the playfield, including banks where several plates share a rule. It covers eight named shots, 31 scoring fixtures and 20 flat switches. The six [plunger skill switches](../crates/pinball-core/tests/scoring.rs) have their own test because the ball passes them before it reaches either flipper.

Numbers are **simulation ticks between releasing a settled catch and pressing the same flipper again**. One tick is 1/120 second. For example, 54–58 is about 450–483 ms. A moving return has different timing. Start on the gold ring and learn the feel of the release. A single tick in this table is a narrow opportunity, especially on a phone.

- **Direct** means the ball reaches the feature before another solid scoring hit, a detected turn or a rollback. It can pass over a switch first.
- **Follow-up** includes banks, descents and controlled exits. A bare number uses the original arm held up. **Tap** means release after the flip and keep both arms down through the gate. **Left**, **right** or **both** show the arms raised for a particular exit.
- A blank cell means that this sweep found no route of that kind. It does not rule out moving shots, nudges, different target states or multiple shots. A listed contact can be part of a longer chain and does not guarantee a safe catch.

| Contact | Left direct | Right direct | Left follow-up | Right follow-up |
| --- | --- | --- | --- | --- |
| Launch ramp and fuel spinner | 54–58 | 54–58 |  |  |
| Hyperspace | 70–75 |  |  |  |
| Black hole | 41–42 | 62 | 45, 66 | 44, 67, 76 |
| Yellow wormhole | 29–31 |  |  |  |
| Red wormhole |  | 29–31 |  |  |
| Green wormhole | 35 | 69 | 36 |  |
| Gravity Well | 55–60 | 55–60 | 28, 38–39, 50, 52–54, 78 | 28, 40–41, 43, 50, 52–54, 68, 78 |
| Orbit |  | 70–75 |  |  |
| Attack bumper at x=275 | 60–61 | 45–46 | 64–65 | 70–75 |
| Attack bumper at x=214 |  |  | 65 / both 54–58 | 46, 61, 70–75 / both 54–58 |
| Attack bumper at x=234 | 59 | 47–49 | 48, 60 / left 54–58 / both 54–58 | 45–46, 61 / left 54–58 / both 54–58 |
| Satellite bumper |  |  | 65 / left 54–58 / both 54–58 | 49, 61, 68, 70–75 / left 54–58 / both 54–58 |
| Launch bumper | 62–63 | 40–44 | 48, 67–69, 76 / left 54–58 | 45, 50, 70–75, 78 / left 54–58 |
| Left slingshot | 12–23 | 78, 80–81 | 24, 37–38, 43–44, 49, 51, 62–63, 68, 76 | 40, 43, 63, 66, 68 |
| Right slingshot | 78, 80–81 | 12–23 | 40, 63, 76 | 24, 38–40, 43, 46, 48–50, 68, 70–75 |
| Left hazards, Top |  |  | 43 / tap 70–75 | 44, 61, 63, 68 / left 70–75 / both 70–75 |
| Left hazards, Middle |  |  | 65 / tap 70–75 | 63 |
| Left hazards, Bottom |  |  | 65 / tap 70–75 | 44, 63 |
| Right hazards, Top | 64 |  | both 54–58 | 46 / both 54–58 |
| Right hazards, Middle | 65 |  | both 54–58 | both 54–58 |
| Right hazards, Bottom | 66 | 38–39 | 48, 59, 61, 67, 76 / both 54–58 | 70–75, 78 / both 54–58 |
| Mission, Top |  |  | 44, 46, 78 / left 54–58 | 44, 61, 64 / left 54–58, 70–75 / both 70–75 |
| Mission, Middle |  | 64 | 43, 45–46 / left 54–58 | 61 / left 54–58 |
| Mission, Bottom | 36–40 | 65–66 | left 54–58 | 77 / left 54–58 |
| Fuel, left |  |  | both 54–58 | tap 70–75 / both 54–58 |
| Fuel, center |  |  |  | tap 70–75 |
| Fuel, right |  |  |  | 46 / tap 70–75 |
| Booster, Top | 67 | 37 | 59, 61 | 47, 70–75, 78 |
| Booster, Middle | 68 | 36 | 44, 51, 63, 69, 76 | 40, 47, 70–75, 78 |
| Booster, Bottom | 69 | 35 | 51, 59, 63 | 40, 43, 47, 70–75 |
| Medal, left | 49–51 | 59 | 66 | 49, 61, 68 |
| Medal, center | 52 |  | 77 / left 54–58 | 49 / left 54–58 |
| Medal, right |  | 50–52 | 48 / left 54–58 | 44, 49, 61 / left 54–58 |
| Multiplier, left |  |  |  | 61, 68 / left 70–75 / both 70–75 |
| Multiplier, center |  |  |  | left 70–75 / both 70–75 |
| Multiplier, right |  |  | left 54–58 | 61 / left 54–58, 70–75 / both 70–75 |
| Destination, Top | 43 |  | 46, 66 | 59, 61, 64 |
| Destination, Middle | 44 |  | 41–42, 45, 66 | 44, 49, 59, 62, 67–68, 76 |
| Destination, Bottom | 45–48 | 60–61 |  | 49, 59, 68 |
| Upper lane, left |  |  |  | 70–75 |
| Upper lane, center |  |  |  | tap 70–75 |
| Upper lane, right |  |  |  | tap 70–75 |
| Launch lane, left | 59 | 50–51 | 52 / both 54–58 | both 54–58 |
| Launch lane, center | 60–61 | 46–48 | 76–77 | 43, 45, 51 |
| Launch lane, right | 62–63 | 41–44 | 44, 51, 68–69 | 50 |
| Left inlane |  |  | 25–27, 70–75 / left 54–58 | 66, 79 / tap 55–58 / left 54–58 |
| Right inlane |  |  | 40, 52, 54–59, 68, 79 | 25–27, 49, 54–58, 60 / tap 70–75 |
| Left outlane |  |  | 28 |  |
| Right outlane |  |  | 38, 50 | 28, 41, 51–52, 65 |
| Bonus lane |  |  | 46–47, 62, 68 / right 70–75 / both 54–58, 70–75 | both 54–58 |
| Space Warp | 45–49 | 60–62 | 44, 65 |  |
| Fuel strip 6/6 |  |  | 43 / right 70–75 / both 70–75 |  |
| Fuel strip 5/6 |  |  | 78 / left 54–58 | 63 / left 54–58 |
| Fuel strip 4/6 |  |  | 43 / tap 70–75 | 77 |
| Fuel strip 3/6 | 35–36 | 67–69 | 38 | 66 |
| Fuel strip 2/6 | 37–39 | 66 |  | 77 |
| Fuel strip 1/6 | 40–42 | 64–65 | 39 |  |
| Right flag | 68–74 | 34–41 | 60, 64 | 48 |
| Left flag | 36–41 | 66–69 | 28, 35, 43, 78 | 64, 77 |

## How the shots were tested

`mise run test-traces` runs this sweep with `--check`. If a layout change cuts off the last route to a contact, the check names it. The normal report prints all windows, including any empty rows, for comparison.

Run `cargo run --release --locked -p pinball-core --example targets` to print the table. The [sweep](../crates/pinball-core/examples/targets.rs) launches into a catch, checks that the ball is stationary and tries all 120 delays in the next second on each arm. It holds the shooting arm or releases it 12 ticks after the flip. On a rail it can select the exit 54 ticks after the flip. The Gravity Well uses a separate setup with five made Hyperspace shots. Each sample stops on return to the flippers, recovery, drain or six seconds of flight. There are no nudges or position edits.

The scanner separates the two flags, two slings and three attack bumpers by the closest matching fixture when a contact is reported. Its direct classification uses the first reported solid hit, sign changes in travel and the rollback state. It is a practical timing guide. Only the ball simulation decides a score.

The [shot tests](../crates/pinball-core/tests/shots/targets.rs) cover each direct red and pink shot and its catch, both outside taps at every tick from 70 through 75, the three launch lanes, the two-way star, Black Hole, and the fuel award before any return gate. [Mission replays](../crates/pinball-core/tests/cadence/routes.rs) include a 75-spin route with seven right shots at tick 37 and the star at 61, a 25-rebound run with a refill after the first 16 and a final ramp, and two separate climbs for Maelstrom’s consecutive fuel and ramp objectives.

## What changed in play

The [opening diagnostic](../crates/pinball-core/examples/openings.rs) plays the first ball for up to a minute. Both versions used the same starting pulls, controller and seeds. The controller reacts to the ball, so different bounces can lead to different presses. Results describe these simulations. A player's timing will vary.

**Shots into the upper right increased from 2.02 to 2.62 per minute.** A shot counts once per press when a free ball reaches the rightmost quarter of the bed above the top quarter line. Banks and pop rebounds count. The [counter](../crates/pinball-core/examples/openings/routes.rs) excludes the initial plunge, all rail and pocket rides, their exits and automatic lifts. The red plates count separately, so a bank shot can hit more than one.

| Measure over 9,361 starts | Before at `139af38` | Current |
| --- | ---: | ---: |
| Balls with a shot into the upper right | 6,942 (74.2%) | 7,679 (82.0%) |
| Shots into the upper right | 14,288 | 18,907 |
| Red plate hits after a flip | 16,112 | 26,385 |
| Automatic lifts of a stuck ball | 26 | 0 |
| First-ball minutes | 7,081.40 | 7,208.37 |
| Time on rails or in pockets | 11.12% | 10.23% |
| Numbered pockets per minute | 1.30 | 1.27 |
| Repeated rail scores per minute | 0.32 | 0.29 |
| Bumper contacts per minute | 13.29 | 18.92 |
| Median free climb above the pivot, table units | 255.9 | 273.3 |
| Climbs to the top third | 69,584 of 207,729 | 72,522 of 198,796 |
| Approaches to the right flipper | 48.6% | 49.6% |
| Approaches to the right after the ramp | 59.8% | 61.1% |
| Presses on the right | 48.8% | 50.0% |
| Balls with 10 or more presses on one side in a row | 327 | 340 |
| Balls reaching zero fuel at least once | 402 (4.3%) | 279 (3.0%) |
| Low or empty tanks full on the exact crest tick | 787 of 787 | 717 of 717 |
| Made ramps that increased the displayed clock | 17,507 of 17,802 | 16,121 of 16,405 |
| Ordinary Cadet missions started / advanced / won | 5,257 / 3,415 / 930 | 5,031 / 3,298 / 1,117 |
| Drains within 2.75 seconds of starting a mission | 4 | 7 |

**Full power.** In 1,177 starts with the plunger fully drawn and both flippers down, 1,074 balls reached the upper right after a flip, up from 832. The standard opening still feeds the right arm. Its share of presses rose from 50.7% to 52.7% and long same-side runs rose from 41 to 60. To open on the left, hold left at release.

**Repeated timing.** With the same flip height on every return, 671 of 2,601 balls had ten or more presses on one side, down from 703. A player can still repeat an Orbit from a right return or a short rebound from either side. Holding left while the ball is on Orbit changes its return.

**Fuel.** In the older layout at `0ea0136`, 3,971 balls ran dry and none of 5,142 low tanks filled at the crest. The spinner now restarts the clock at 33 seconds even if the display already reads 33. The low-fuel counts use at most 11 seconds showing before the scoring tick and exclude rollbacks. Full-power and fixed-height runs filled 84 of 84 and 225 of 225 low tanks respectively.

Run `cargo run --release --locked -p pinball-core --example openings -- --routes` for the route totals. Use `--full`, `--steady` or `--aimed` in place of `--routes` for full launches, repeat timing or independent delays on aimed shots. Omit the final two arguments for mission outcomes.

## Design references

The [Attack from Mars rules](https://pinball.org/rules/attackfrommars2.html) distinguish entering the left ramp from reaching the switch at its top. In [Foo Fighters, New York mode](https://pinside.com/pinball/machine/foo-fighters-le/details), a spinner hit during the build lockout can add three seconds. Ion Harbor combines a visible spinner with one full refill on a completed climb. The [Mission Pinball Framework layout guide](https://missionpinball.org/latest/physical_building/layout_considerations/) recommends checking the width of shot paths and giving players a controllable orbit return. That informed the separate checks for direct shots, banked contacts and catches.
