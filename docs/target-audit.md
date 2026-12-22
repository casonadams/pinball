# Finding a shot from either flipper

**For fuel, release a settled catch and flip again on blue.** From either flipper the center ramp pays at the green spinner. Clearing it gives a full 33 seconds on any return. If the ball falls back, catch on the side marked by the gold arrows and try again. A lit Gravity Well sits in front of the ramp. Shoot blue once to collect the well, then again for the refill.

[See the low-fuel cue](refuel.webp) · [Compare shots in the map](shot-map.webp) · [Read the mission guide](../README.md#choose-a-return)

## What changed

The previous layout at `0ea0136` let a good climb sail past the fuel strip. Getting a full refill could take a second input to change the return. The spinner now uses the crest crossing that already awards the made ramp. The gate changes the return path. It awards nothing on its own.

| What you see | What happens |
| --- | --- |
| The ball rolls back below the spinner | No ramp or fuel award. |
| The ball clears the spinner | The clock fills immediately. You can change the exit afterward. There is no extra scoring switch or mission flag turn. |
| Fuel expires | The active mission ends. Select a fresh mission and the next made ramp can refill and start it. |

The six small switches above Orbit still give top-ups. The bonus lane and the three top green targets can still fill the tank. These switches have no competing fuel label or pulse. At 11 seconds the blue ramp gets green arrows and the shot map opens on the refill. The two small orange flags are the spin targets for Cosmic Plague.

## Which shots opened up

| From a settled catch | Previous layout | With the spinner |
| --- | ---: | ---: |
| Contacts reached by a direct shot from at least one side | 25 | 30 |
| Direct from both sides | 16 | 21 |
| Reachable from either side independently, including follow-ups | 41 | 43 |
| Reachable by at least one route | 57 of 59 | 59 of 59 |
| At least five consecutive timings with the same controls | 35 | 44 |
| Only isolated single-tick timings | 13 | 5 |

**How forgiving are the shots?** Five consecutive timings let a player aiming at the middle be a frame early or late at 60 Hz. That includes the center ramp from either side. Of the 44 contacts with this margin, 11 have it on a direct shot. Banks and returns provide the rest. The five narrowest are the top Destination plate, both outlanes and the two smallest fuel top-ups. None is required for a full tank.

For this comparison, join consecutive direct and follow-up timings when the same flipper stays raised. Keep each tap or gate choice separate. For example, a left flip at tick 35 reaches the green pocket directly and 36 reaches it on a deflection. The same input works at both timings.

- **Black hole** moved out from the outer lane to the opening beneath the blue bank. Flip at about 350 ms on the left or 517 ms on the right. This is a precision shot. Widening the opening into the multiplier return would collect balls headed for the left flipper.
- **Launch lanes** below the cyan bumper now register the ball going either way. From a right catch, 350, 392 and 425 ms reach the right, center and left switches respectively. The rollovers leave the ball free to reach the next feature.
- **Space Warp** is the pink star just left of the ramp. A straight pass works from both sides. The switch used to require a return across the lower field.
- **Middle and far upper lanes** are a tap off the green tip on the right. Leave both arms down until the ball leaves Orbit, then catch right. Holding right alone keeps the usual path through the near lane and bumpers.
- **Left hazards** are a tap off the purple tip on the left. Leave both arms down through the gate, then catch left. The bank shot also reaches the two-thirds fuel switch. This switch and the far upper lane were the two gaps in the previous sweep.

## How to read the table

The in-game map shows 30 examples. This table lists every scoring location on the playfield, including banks where several plates share a rule. It covers eight named shots, 31 scoring fixtures and 20 flat switches. The six [plunger skill switches](../crates/pinball-core/tests/scoring.rs) have their own test because the ball passes them before it reaches either flipper.

Numbers are **simulation ticks between releasing a settled catch and pressing the same flipper again**. One tick is 1/120 second. For example, 54–58 is about 450–483 ms. A moving return has different timing. Start on the gold ring and learn the feel of the release. A single tick in this table is a narrow opportunity, especially on a phone.

- **Direct** means the ball reaches the feature before another solid scoring hit, a detected turn or a rollback. It can pass over a switch first.
- **Follow-up** includes banks, descents and controlled exits. A bare number uses the original arm held up. **Tap** means release after the flip and keep both arms down through the gate. **Left**, **right** or **both** show the arms raised for a particular exit.
- A blank cell means that this sweep found no route of that kind. It does not rule out moving shots, nudges, different target states or multiple shots. A listed contact can be part of a longer chain and does not guarantee a safe catch.

| Contact | Left direct | Right direct | Left follow-up | Right follow-up |
| --- | --- | --- | --- | --- |
| Launch ramp and fuel spinner | 54–58 | 54–58 |  |  |
| Hyperspace | 70–75 |  |  |  |
| Black hole | 41–42 | 62 | 45 | 44, 67, 76 |
| Yellow wormhole | 29–31 |  |  |  |
| Red wormhole |  | 29–31 |  |  |
| Green wormhole | 35 | 69 | 36 |  |
| Gravity Well | 55–60 | 55–60 | 28, 38–39, 52–54, 66–68, 78 | 43, 51–54, 68, 78 |
| Orbit |  | 70–75 |  |  |
| Attack bumper at x=275 | 60–61 | 45–46 |  | 49, 70–75, 78 |
| Attack bumper at x=214 |  |  | both 54–58 | 46, 49, 61, 70–75 / both 54–58 |
| Attack bumper at x=234 | 59 | 47–49 | 60 / left 54–58 | 45–46, 61, 70–75 / left 54–58 |
| Satellite bumper |  |  | left 54–58 | 49, 61, 68, 70–75 / left 54–58 |
| Launch bumper | 62–63 | 40–44 | 48, 51 / left 54–58 | 38, 45, 50, 70–75, 78 / left 54–58 |
| Left slingshot | 12–23 | 78, 80–81 | 24, 37–38, 43–44, 49, 59, 61–62 | 43, 63, 66, 68 |
| Right slingshot | 78, 80–81 | 12–23 | 40 | 24, 38, 43, 48, 50, 68, 78 |
| Left hazards, Top |  |  | 43 / tap 70–75 | 44, 61, 63, 68 / left 70–75 / both 70–75 |
| Left hazards, Middle |  |  | tap 70–75 | 63 |
| Left hazards, Bottom |  |  | tap 70–75 | 44, 63 |
| Right hazards, Top |  |  | both 54–58 | 78 / both 54–58 |
| Right hazards, Middle |  |  | both 54–58 | both 54–58 |
| Right hazards, Bottom |  |  | both 54–58 | 70–75, 78 / both 54–58 |
| Mission, Top |  |  | 44, 46, 78 / left 54–58 | 44, 61, 64 / left 54–58, 70–75 / both 70–75 |
| Mission, Middle |  | 64 | 43, 45–46 / left 54–58 | 61 / left 54–58 |
| Mission, Bottom | 36–40 | 65–66 | left 54–58 | 77 / left 54–58 |
| Fuel, left |  |  |  | 49 / tap 70–75 |
| Fuel, center |  |  |  | 49 / tap 70–75 |
| Fuel, right |  |  |  | 46 / tap 70–75 |
| Booster, Top | 64 | 39 | 44, 65 | 40, 70–75, 78 |
| Booster, Middle | 65–66 | 36–38 | 44, 51, 63, 67 | 40, 46, 70–75, 78 |
| Booster, Bottom | 67–69 | 35 |  | 36, 46–47, 70–75, 78 |
| Medal, left | 49–51 | 59 |  | 49, 68 |
| Medal, center | 52 |  | 77 / left 54–58 | 49 / left 54–58 |
| Medal, right |  | 50–52 | 48 / left 54–58 | 44, 49 / left 54–58 |
| Multiplier, left |  |  |  | 68 / left 70–75 / both 70–75 |
| Multiplier, center |  |  |  | left 70–75 / both 70–75 |
| Multiplier, right |  |  | left 54–58 | 49, 61 / left 54–58, 70–75 / both 70–75 |
| Destination, Top | 43 |  | 46 | 49, 59, 64 |
| Destination, Middle | 44 |  | 41–42, 45 | 44, 49, 59, 62, 67–68, 76 |
| Destination, Bottom | 45–48 | 60–61 |  | 49, 59, 68 |
| Upper lane, left |  |  |  | 49, 70–75 |
| Upper lane, center |  |  |  | 49 / tap 70–75 |
| Upper lane, right |  |  |  | tap 70–75 |
| Launch lane, left | 59 | 50–51 | 48, 52 / both 54–58 | both 54–58 |
| Launch lane, center | 60–61 | 46–48 | 77 | 43, 45, 51 |
| Launch lane, right | 62–63 | 41–44 | 44 | 50 |
| Left inlane |  |  | 25–27, 70–76 / left 54–58 | 66, 79 / tap 55–58 / left 54–58 |
| Right inlane |  |  | 40, 48, 54–59, 69, 79 | 25–27, 43, 54–58, 60 |
| Left outlane |  |  | 28, 68 |  |
| Right outlane |  |  | 38, 50, 52 | 28, 41, 51, 65 |
| Bonus lane |  |  | 46–47, 62 / right 70–75 / both 54–58, 70–75 | 52 / both 54–58 |
| Space Warp | 45–49 | 60–62 | 44 |  |
| Fuel strip 6/6 |  |  | 43 / right 70–75 / both 70–75 |  |
| Fuel strip 5/6 |  |  | 78 / left 54–58 | 63 / left 54–58 |
| Fuel strip 4/6 |  |  | 43 / tap 70–75 |  |
| Fuel strip 3/6 |  |  | 35–36 | 66, 69 |
| Fuel strip 2/6 |  |  |  | 77 |
| Fuel strip 1/6 |  |  | 39 | 64 |
| Right flag | 68–74 | 34–41 | 60, 63 | 48, 70–75 |
| Left flag | 36–41 | 66–69 | 28, 35, 43, 48, 68, 78 | 64, 77 |

## How the shots were tested

`mise run test-traces` runs this sweep with `--check`. If a layout change cuts off the last route to a contact, the check names it. The normal report prints all windows, including any empty rows, for comparison.

Run `cargo run --release --locked -p pinball-core --example targets` to print the table. The [sweep](../crates/pinball-core/examples/targets.rs) launches into a catch, checks that the ball is stationary and tries all 120 delays in the next second on each arm. It holds the shooting arm or releases it 12 ticks after the flip. On a rail it can select the exit 54 ticks after the flip. The Gravity Well uses a separate setup with five made Hyperspace shots. Each sample stops on return to the flippers, recovery, drain or six seconds of flight. There are no nudges or position edits.

The scanner separates the two flags, two slings and three attack bumpers by the closest matching fixture when a contact is reported. Its direct classification uses the first reported solid hit, sign changes in travel and the rollback state. It is a practical timing guide. Only the ball simulation decides a score.

The [shot tests](../crates/pinball-core/tests/shots/targets.rs) cover both outside taps at every tick from 70 through 75, the three launch lanes, the two-way star, Black Hole, and the fuel award before any return gate. [Mission replays](../crates/pinball-core/tests/cadence/routes.rs) include a 75-spin route with six right shots at tick 39 and the star at 61, a 25-rebound run with three refills, and two separate climbs for Maelstrom’s consecutive fuel and ramp objectives.

## What changed in play

The [opening diagnostic](../crates/pinball-core/examples/openings.rs) used the same controller and seeds on both versions. It reacts to the ball, so different bounces can lead to different presses. The counts describe simulated first balls. Player success rates will vary. The `--routes` run varies the launch from 0 to 850 ms and the initial firing height across 11 settings. It tracks each ball until the first drain or 60 seconds. A separate run stops at the first ordinary Cadet mission outcome, a Science start, drain or the time limit.

| Measure over 9,361 starts | Before at `0ea0136` | With the spinner |
| --- | ---: | ---: |
| Balls reaching zero fuel at least once | 3,971 (42.4%) | 402 (4.3%) |
| Low or empty tanks full on the exact crest tick | 0 of 5,142 | 787 of 787 |
| Completed ramps that increased the displayed clock | 0 of 18,405 | 17,507 of 17,802 |
| First-ball minutes | 7,162.06 | 7,081.40 |
| Time on rails or in pockets | 12.14% | 11.12% |
| Numbered pockets per minute | 1.32 | 1.30 |
| Repeated rail scores per minute | 0.42 | 0.32 |
| Bumper contacts per minute | 17.26 | 13.29 |
| Median free climb above the pivot, table units | 274.5 | 255.9 |
| Climbs to the top third | 68,488 | 69,584 |
| Approaches to the right flipper | 48.7% | 48.6% |
| Approaches to the right after the ramp | 64.6% | 59.8% |
| Balls with 10 or more presses on one side in a row | 322 | 327 |
| Ordinary Cadet missions started / advanced / won | 4,847 / 2,739 / 619 | 5,257 / 3,415 / 930 |
| Drains within 2.75 seconds of starting a mission | 2 | 4 |

A full tank already reads 33. A new refill can restart the clock within that same second. The 787 checks cover made ramps with at most 11 seconds showing before the crest. They exclude rolls that turn back. Separate full-power and fixed-height runs reached 33 on 108 of 108 and 286 of 286 low-fuel climbs respectively.

**The tradeoff is fewer bumper contacts on casual taps.** Holding right through Orbit still feeds the regular bumper route. The new tap gives the player a different return. The Orbit decision came down to three clean exits after screening 18 trajectories. A faster exit produced the fewest long streaks in varied play (318) and gave only 1.18 seconds from the gate to the approach line above the flippers. The five-bumper exit gave 2.53 seconds and 357 streaks. The selected three-bumper exit passes close to the center of the far switch, gives about 1.38 seconds and had the fewest streaks of the three when the same firing height was repeated (703 of 2,601). Repeating the same input can still create long runs.

Run `cargo run --release --locked -p pinball-core --example openings -- --routes` for the route totals. Use `--full`, `--steady` or `--aimed` in place of `--routes` for full launches, repeat timing or independent delays on aimed shots. Omit the final two arguments for mission outcomes.

## Design references

The [Attack from Mars rules](https://pinball.org/rules/attackfrommars2.html) distinguish entering the left ramp from reaching the switch at its top. In [Foo Fighters, New York mode](https://pinside.com/pinball/machine/foo-fighters-le/details), a spinner hit during the build lockout can add three seconds. Ion Harbor combines a visible spinner with one full refill on a completed climb. The [Mission Pinball Framework layout guide](https://missionpinball.org/latest/physical_building/layout_considerations/) recommends checking the width of shot paths and giving players a controllable orbit return. That informed the separate checks for direct shots, banked contacts and catches.
