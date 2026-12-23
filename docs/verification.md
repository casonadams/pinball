# Ion Harbor Pinball verification

## Local candidate

The 2026-12-23 UTC working tree is based on `41d868a`. The checks used macOS 26.6.2 on arm64, Rust 1.100.1, NSH 0.10.1, Node 26.13.1 and Chromium headless shell 151.0.7922.34. The builds and measurements below are local. Public visibility, the live Pages deployment and physical phones still need verification.

## Lower playfield and score

The previous return guide changed from about 24 degrees to 54 degrees just before the flipper. The ball could leave the guide, fall across the hinge and land partway down the arm. The final guide segment now shares the resting arm’s incline of about 21.4 degrees. The two flipper shafts, arm length and center gap are unchanged. [Inlanes and slingshots](../app/src/art/lower.rs) use the same points as the [collision surfaces](../crates/pinball-core/src/fixtures.rs).

| Check | Observation |
| --- | --- |
| [Rolling and catching](../crates/pinball-core/tests/physics/inlanes.rs) | A left Hyperspace return and right ramp return rolled past the pivot without losing contact or speed. An early hold let the ball settle at the pivot. Leaving the arm down let it roll off the tip. After taking the left exit of a right ramp shot, a flip 47 ticks after the return switch cleared the blue ramp. Waiting four more ticks (about 33 ms) hit the spinner and cleared Hyperspace. Across six right and five left ramp returns, flipping as the ball reached the near edge of blue made another ramp. A slightly later flip made Orbit on the right or Hyperspace on the left. |
| Long same-side runs | Across the three [opening sweeps](target-audit.md#what-changed-in-play), 519 varied, 55 full-power and 556 fixed-height starts reached ten consecutive presses on one arm. A separate replay stopped input after releasing that tenth press. All 1,130 drained within 1,450 ticks (12.1 seconds) without a lift. |
| Score | The packaged HUD displayed `0` on a new game and `16,750` on the standard full launch and right catch. At 890 × 580, 1280 × 800 and 390 × 844 the table and persistent controls stayed in place as the score grew. In separate Science playthroughs, `1,991,500` fit on one line at 320 × 568 and `1,983,500` fit at 890 × 580. |
| Build ID | The desktop panel and the Guide displayed `Build 41d868a+`. The suffix marks a build with local edits. In a clean checkout the web task chose `41d868a`. A source copy without Git metadata inside another checkout showed `Build v0.1.0` on desktop and phone. Changing only the build identifier to `41d868a` and rebuilding changed the visible label on both screens. |

A separate test profile started with a best score of `4,939,750`. At 1440 × 900 a change in the mission description used to shift the score by 4.5 CSS pixels. The [desktop panel](../app/src/layout.rs) now gives the logo, score and instruments consistent spacing. The score card stayed at the same coordinates and kept the best score through a full launch and a right catch. The score, best, rank and fuel labels stayed in place through a drain at 890 × 580, 1440 × 580, 1024 × 768, 1280 × 800 and 1440 × 900. The [offline test](../tools/play.mjs) checks the score label after all six drains and the restart with both keyboard and touch.

## Launch and upper-right shots

The previous full plunge left its lane at y = 246 with an abrupt diagonal kick. The [new launch lane](../crates/pinball-core/src/launcher.rs) stays straight to y = 112, curves around a 76-unit radius and releases near y = 37. Gravity changes the speed throughout the bend. The rail removes radial motion in each of the four substeps per tick. A weak ball can roll back. The [painted rails and flaps](../app/src/art/shooter.rs) share the bend and gate positions with the simulation.

[Bronco's plunger lane](https://pinball.org/rules/bronco.html) leads to an arch above its rollovers. The [Mission Pinball Framework coil guide](https://missionpinball.org/latest/mechs/coils/recycle/) describes a reset interval between firings. Ion Harbor uses its own geometry and an eight-tick reset per pop bumper. During that interval the ball can rebound from the skirt. Another bumper can fire immediately.

| Check | Observation |
| --- | --- |
| Standard full release | In `139af38`, eight pops fired between ticks 93 and 128. Now the ball clears the top gate at tick 91, hits a bumper at 114, banks off the top red plate at 136 and hits another bumper at 174. Holding right after release catches it at 16,750. |
| [Four full-release inputs](../crates/pinball-core/tests/physics/launcher.rs) | Both, neither, left and right held at release followed the arch and exited along its tangent. The three full-power mission choices and six skill awards remain available. |
| [Plunger sweep](../crates/pinball-core/examples/openings/plunges.rs) | All 8,501 pulls from 0 through 850 ms at 0.1 ms spacing cleared the lane, scored and drained within 1,818 ticks (15.15 seconds) without a lift. None crossed back through the divider. A second pass caught all 4,225 skill returns, 2,649 on the left and 1,576 on the right. |
| Bank clearances | Four pulls used to stop between gold plates, and a rally could lodge above the blue plates. The [return tests](../crates/pinball-core/tests/physics.rs) cover these paths without an automatic lift. A denser local sweep at 0.01 ms spacing found no lift or rail crossing in 85,001 hands-off launches. The longest took 1,997 ticks. All 42,250 skill returns in the denser sweep were catchable. |
| [Upper-right access](target-audit.md#what-changed-in-play) | The same 9,361 starting conditions yielded 18,931 free shots into the corner, up from 18,907 at `41d868a`. Both layouts had zero automatic lifts. The right share of presses after full launches went from 52.7% to 48.3%. |

The earlier 20-second launch comparison used actual frames from both packaged builds at 390 × 759 CSS pixels and 2× density with keyboard input. It shows the same full pull with a right catch, a slower view of the arch, then a right backhand and left cross-table shot. Touch playthroughs use separate fresh profiles.

## Phone controls

Two faults produced unresponsive gameplay pads while navigation still worked. The previous stuck-flipper recovery canceled every held pointer missing from a second listener's list on the next frame. A second problem occurred when a button press reached the host without an identifiable touch point. Menu and Pause already used button presses. The gameplay pads now accept them too. A normal touch retains ownership, and a fallback launch needs a completed press to fire.

The [packaged pad tests](../tools/check_pads.mjs) use browser gestures in a fresh Chromium profile. The tests suppress selected events or change which identifiers and targets are available. These are reproductions of the symptoms. The event sequence on the affected phone in Brave is unknown.

| Input condition | Observed result |
| --- | --- |
| Button presses only | With the same input positions, Pause and Resume worked on both builds. At `1d05303` both flippers stayed down and the launcher stayed idle. The new build lit each pad, raised and lowered the corresponding arm, charged to 100%, launched and scored. Cancellation left the ball in the shooter. |
| Window misses the starts | Holding, changing aim and releasing the other thumb left the launcher charging. Only releasing the launch pad fired the ball. |
| Signed or shared pointer IDs | Independent touch identifiers kept each thumb in control of its own pad. The charge survived a flipper release. |
| Shared or missing IDs with no TouchEvents | The first release could go to the last button pressed. Tracking the original pad and primary contact kept both arms independent. A canceled pull with both hands down left the flippers at rest and the launcher ready. |
| Touch without a pointer | The event target or the initial contact coordinates identified the button. The fallback handled a charge, cancellation and a full plunge. |
| Pointer releases lost before dispatch | When a finger left one pad, that arm dropped while the other stayed raised. A keyboard hold survived the last touch lifting. An interrupted pull canceled. |

## Refueling

The [crest tests](../crates/pinball-core/tests/shots/targets.rs) cover all six timings from 62 through 67 ticks on each flipper, low and empty tanks, the award before the gate and all four exits. A tilt, a rollback or passing under the track gives no fuel. The [ranked tests](../crates/pinball-core/tests/ranked.rs) distinguish the two consecutive ramp objectives in Maelstrom.

On the [phone layout](refuel.webp), a green spinner sits at the top of the center ramp. The [browser checks](../tools/check_missions.mjs) sampled a cycle of the mission light, the green refill cue at 11 seconds, the blade after the shot and the restored Orbit light. Keyboard with reduced motion kept the blade and guidance steady. With touch, the blade rotated after the crossing. Both hands filled the clock before a change of flipper. The old strip stayed quiet. Opening the shot map at low fuel showed the 533 ms climb, preserved the ramp while switching sides and left the live clock paused.

The [first-ball measurements](target-audit.md#what-changed-in-play) count 251 of 9,361 balls reaching zero at least once, down from 279 at `41d868a`. All 641 climbs with 11 seconds or less at the start of the scoring tick showed 33 seconds afterward. The six top-up switches registered 44,652 crossings in either direction and 9,137 increases in displayed fuel. A pass between adjacent switch centers now registers exactly once.

## Shot variety

At the lower ends of the slingshots the post centers are 180 units apart. After subtracting the six-unit rubber radius and six-unit ball radius at each end, the ball’s center has a clear span of 156 units. This is narrower than the 184 units in `41d868a` and wider than the original 97. The 384-unit bed, separate 26-unit shooter lane and flipper pivots at y = 520 are unchanged from `41d868a`.

The comparisons cover three highly rated games in the [Pinside community rankings](https://pinside.com/pinball/top-100) and a [best seller documented by the Pacific Pinball Museum](https://www.pbs.org/wgbh/roadshow/appraisals/field-trip-pacific-pinball-museum/). The useful question for each was what a player could aim for, what happens on a miss and where to prepare for the next shot. The published guides give no common target rate for pocket entries.

- In [Attack from Mars](https://www.pinball.org/rules/attackfrommars2.html) the entry gate and the switch for a made ramp are separate. A strong shot returns to a known flipper. Ion Harbor measures the approach along the rail, carries speed up a slope and scores once at the crest.
- The left ramp on [Medieval Madness](https://www.pinball.org/rules/medievalmadness.html) gives a missed shot a route toward the other flipper. Here a short climb reverses down the same track. The guide identifies the receiving arm. A slight downhill grade beyond the Orbit crest keeps a marginal success moving through the gate.
- [Stern’s Godzilla rules](https://www.sternpinball.com/wp-content/uploads/2022/06/Godzilla-Rulesheet.pdf#page=14) describe setting up a scoop shot from a catch. Its [play guide](https://www.kineticist.com/news/godzilla-pinball-tutorial) distinguishes short shots above the slings from the longer routes. All three numbered pockets here have a backhand from a catch. A fast ball crossing a narrow section of the opening can skip past the rim and continue to the upper field.
- In [The Addams Family](https://pinball.org/rules/addamsfamily.html) the center ramp can light a follow-up shot and feed the ball down the right inlane. In Ion Harbor the blue ramp starts a selected mission. A right hold sets up a right catch. Tapping from the right can transfer to the left. The HUD names the next shot. When a numbered pocket redirects the ball, arrows show the actual exit and the hint names the receiving flipper.

### How the ball gets there

The [flipper model](../crates/pinball-core/src/flippers.rs) separates the swing from the held position, a distinction also described in the [Visual Pinball Engine guide](https://docs.visualpinball.org/creators-guide/manual/mechanisms/flippers.html). The face sweeps in four 120 Hz ticks. Contact farther out on the arm has more surface speed. Only an upstroke can power the ball. The blue and tip marks illustrate the result of the motion. They never steer the ball.

The [rail model](../crates/pinball-core/src/shots/tracks.rs) projects the incoming velocity along the entrance, subtracts energy for a glancing contact and uses the same height profile as the artwork. For a solid sphere [rolling without slipping](https://openstax.org/books/university-physics-volume-1/pages/11-1-rolling-motion), translation gets a factor of 5/7 of the downhill acceleration. The table pitch is already included in the playfield gravity. The game adds drag and uses free fall at an open gate. For a numbered pocket it estimates the time over the opening from the chord of the shot. A ball needs enough time to fall one unit past the lip. These are game-scale approximations.

The [shot tests](../crates/pinball-core/tests/shots/approaches.rs) use real launches and presses. The blue ramp scores at ticks 62–67 after release from a settled catch. At tick 61 it climbs partway and rolls back to the opposite arm. Right Orbit and left Hyperspace score at ticks 79–84. The three rail shots tolerate a frame either side of their marks at 60 Hz. A side pocket accepts ticks 40–41. From a right catch, tick 77 slips past pocket 3, tick 78 makes it and tick 79 reaches Orbit.

### Catch and return measurements

The [target guide](target-audit.md) lists all 59 contacts, including 37 available directly and 52 reachable from either flipper with follow-ups. From a right catch a 71-tick flip crosses Space Warp and enters the black hole. The six plunger awards have their own [test](../crates/pinball-core/tests/scoring.rs).

The [aimed replay](../crates/pinball-core/examples/openings/aimed.rs) varies every shot delay independently around tick 64 for the ramp and tick 81 for Orbit. Each win requires a 500,000-point Cadet mission. All combinations succeeded within a frame either side at 60 Hz.

| Press tolerance around each mark | Target Practice | Re-entry Training | Launch Training |
| --- | ---: | ---: | ---: |
| ±2 ticks (16.7 ms) | 125/125 | 625/625 | 625/625 |
| ±3 ticks (25 ms) | 216/343 | 1,296/2,401 | 1,296/2,401 |
| ±4 ticks (33.3 ms) | 216/729 | 1,296/6,561 | 1,296/6,561 |
| ±6 ticks (50 ms) | 294/2,197 | 2,058/28,561 | 1,296/28,561 |

<details>
<summary>Earlier playfield comparisons through 0ea0136, before the crest spinner</summary>

The measurements, recording and descriptions in this section belong to the earlier versions. For the current shot paths and rates use the [target guide](target-audit.md).

### Two shots to try on both tables

Launch at full charge with neither flipper held. Hold right until the ball settles. Release right, wait the indicated time and press right again. Start fresh for each shot. These results matched in the simulator and in recordings of the two packaged games with keyboard input.

| Delay from release | Previous table at `ac5ba66` | Table at `0ea0136` |
| --- | --- | --- |
| 46 ticks, about 383 ms | Enters the launch ramp | Passes the ramp and reaches the upper bumpers |
| 62 ticks, about 517 ms | Falls into pocket 1 | Travels up the left side to the top rail |

The side-by-side recording uses the same drawing scale of 1.5 CSS pixels per table unit and lines up the flipper pivots vertically. It plays at half speed. The previous game is on the left, the wider table on the right. The sounds are the game's synthesized cues timed to the recorded events.

### Flipper balance

The open part of the wide table was already close to even. In the previous wide build every measured return after a blue ramp approached from the right, as did most launches. The new ramp allows a [shot pass](https://www.pinballnews.com/learn/skills/index.html) across the table. A shot entering at a leftward angle can take the cross-table exit when both arms are down. Keeping right raised closes that exit. A left hold still selects a target bank. The game uses the approach velocity and gate position, with no counter that forces alternation.

On the launcher, a short pull to switches 1 or 2 uses the near chute. Switches 3 through 6 direct the ball across the open floor. A full plunge aimed left selects Target Practice and returns to the left. An unaimed full plunge still selects Re-entry Training and starts on the right. These choices keep an opening reproducible.

The [balance measurements](../crates/pinball-core/examples/openings/balance.rs) use the same controller and input seeds against both cores. An approach is a free ball crossing downwards 40 units above the pivots within 100 units of center. A route is the last track or pocket before that crossing. A press is a separate measurement. One approach can lead to multiple attempts or a miss.

| Share on the right, 9,361 first balls | Wide table at `7ba2855` | Table at `0ea0136` |
| --- | ---: | ---: |
| First approach | 86.3% | 55.1% |
| After blue ramp | 100.0% | 64.6% |
| After Orbit | 79.0% | 74.6% |
| After Hyperspace | 41.4% | 34.0% |
| Open field after the first approach | 49.1% | 48.9% |
| All approaches | 54.7% | 48.7% |
| All presses | 54.5% | 48.4% |

There were 117,441 left presses and 110,206 right presses. The fraction of consecutive presses on the same side fell from 59.8% to 56.0%. The number of balls with ten or more consecutive presses on one side fell from 618 to 322. Of those reaching a fifth press, 8,009 out of 9,019 used both hands by then, up from 7,689 out of 9,006. These scripted runs describe specific styles of play. Repeatedly holding right through the ramp continues to favor that hand.

- With `--full`, all 1,177 starts use an unaimed full plunge, eleven initial heights and 107 seeds. The right share of presses went from 54.5% to 50.2% (13,596 left and 13,701 right). Of the runs reaching five presses, 1,055 of 1,130 (93.4%) used both hands by then, up from 998 of 1,134 (88.0%). Ten-press runs affected 33 balls, down from 66.
- With `--steady`, each ball uses a fixed trigger height. Right presses went from 57.9% to 50.2%. Ten-press runs affected 727 of 2,601 balls, down from 949.

### Route measurements

Run `cargo run --release --locked -p pinball-core --example openings -- --routes` for the [route comparison](../crates/pinball-core/examples/openings/routes.rs). Both versions used the same [controller](../crates/pinball-core/examples/openings.rs) compiled against each core. Pulls span 0 through 850 ms in whole milliseconds. Eleven first-flip thresholds range from 40 units above to 10 below the pivot. Every two ticks the controller checks for a descending ball, presses the nearer arm for 14 ticks and waits at least 30 ticks between presses. Subsequent trigger heights use a fixed seed. No nudges are used. Each route run ends on the first drain or after 60 seconds, including time after mission awards.

| 9,361 first balls per version | Previous table at `ac5ba66` | Table at `0ea0136` |
| --- | ---: | ---: |
| Minutes sampled | 6,896.21 | 7,162.06 |
| Mean time per opening | 44.20 s | 45.91 s |
| Mean time outside rails and pockets | 33.15 s | 40.33 s |
| Time on rails or in pockets | 25.01% | 12.14% |
| Ascents measured | 283,335 | 205,903 |
| Median clear height above the pivot | 130.1 | 274.5 |
| Reached 200 units above the pivot | 44,220 (15.61%) | 155,907 (75.72%) |
| Reached the upper third | 22,919 (8.09%) | 68,488 (33.26%) |
| Numbered pockets per minute | 10.88 | 1.32 |
| Rail entries per minute | 12.70 | 6.33 |
| Rail awards per minute | 12.70 | 4.53 |
| Launch ramp awards per minute | 6.83 | 2.57 |
| Orbit awards per minute | 1.88 | 0.91 |
| Hyperspace awards per minute | 3.99 | 1.05 |
| Repeated rail awards per minute | 3.28 | 0.42 |
| Target hits per minute | 45.08 | 37.72 |
| Bumper hits per minute | 23.09 | 17.26 |

An ascent starts if a free ball clears 44 units above the pivot within 26 ticks of a press. It ends when the ball turns downward, enters a track or pocket, or hits a target, bumper or sling. Spinners and flat switches let the shot continue. The measurement records the greatest height above the pivot. The percentages use qualifying ascents as the denominator. A repeat means the same rail scored twice without a different shot, target or bumper between.

### Repeated visits to the numbered pockets

The same route run also counts visits per first ball. Two entries into any numbered pockets form a close pair when they are at most three seconds apart. Four or more visits in succession with each gap at most three seconds count as a streak. This threshold measures repetition and has no effect on the rules.

| Out of 9,361 first balls | Previous table at `ac5ba66` | Table at `0ea0136` |
| --- | ---: | ---: |
| Balls with zero visits | 892 | 3,845 |
| Balls with exactly one visit | 462 | 2,928 |
| Median visits per ball | 9 | 1 |
| Visits per ball at the 95th percentile | 16 | 3 |
| Most visits on one ball | 25 | 8 |
| Close pairs across all balls | 31,225 | 700 |
| Balls with a streak of four or more | 2,604 (27.8%) | 7 (0.07%) |

### What happens if you always flip at the same point?

Run `cargo run --release --locked -p pinball-core --example openings -- --steady` for a stricter check. The controller keeps the same trigger height for the whole ball. It covers 51 heights at one-unit intervals and 51 pulls at 17 ms intervals. Everything else follows the route run above.

| Out of 2,601 first balls | Previous table at `ac5ba66` | Table at `0ea0136` |
| --- | ---: | ---: |
| Numbered pocket visits per minute | 7.18 | 1.24 |
| Median visits per ball | 2 | 0 |
| Visits per ball at the 95th percentile | 22 | 4 |
| Most visits on one ball | 63 | 8 |
| Balls with a streak of four or more | 423 | 0 |

During tuning, mirrored ejectors still produced a loop between 1 and 2 on a late flip. Both kickers now have about the same speed, with 1 aimed down the left guide and 2 onto the right flipper face. A [regression test](../crates/pinball-core/tests/shots/approaches.rs) uses the same late flip to send the ball past 2 and up to the right hazard bank. A held flipper can still catch the return, and a deliberate repeat still scores. The game uses no cooldown or random rejection to break a streak.

A separate local check started with four pocket shots. From each one it tried 209 trigger heights between 480 and 532 and every starting offset for input every one, two, three or four ticks. Of these 8,360 returns, 7,982 stopped at one visit, 360 reached two and 18 reached three before a drain or a gap longer than three seconds. This samples specific timing patterns. Other patterns can still make consecutive pockets.

### Earlier playability measurements

Run the same command without `-- --routes` to measure ordinary starter missions. This run stops on the first drain, expiry, completed mission, Science start or 60 seconds.

| 9,361 openings per version | Started | Made progress | Completed | Drained within 2.75 s of starting |
| --- | ---: | ---: | ---: | ---: |
| Previous table at `ac5ba66` | 6,515 | 5,182 | 2,719 | 33 |
| Wide table at `7ba2855` | 4,623 | 2,649 | 618 | 7 |
| Table at `0ea0136` | 4,847 | 2,739 | 619 | 2 |

There is a tradeoff. Longer clear shots and fewer automatic rail awards make it harder to advance by repeatedly flipping at a descending ball. This controller never sets up a catch or aims for the next objective. The guided runs below show what is achievable with aimed shots. Neither measurement estimates the success rate of human players.

For a complementary test, run `cargo run --release --locked -p pinball-core --example openings -- --aimed`. The [aimed controller](../crates/pinball-core/examples/openings/aimed.rs) uses a full plunger and the appropriate opening flipper. It catches Target Practice on the left and the other two on the right, then aims for the ramp at tick 56 and Orbit at tick 72 as needed. Each press varies independently over every integer tick in the stated range. A successful sequence earns 500,000 mission points and catches the return after every shot. A missed catch or failed award ends the attempt without a recovery shot.

| Press tolerance around each mark | Target Practice | Re-entry Training | Launch Training |
| --- | ---: | ---: | ---: |
| ±2 ticks (16.7 ms) | 125/125 | 625/625 | 625/625 |
| ±3 ticks (25 ms) | 180/343 | 1,080/2,401 | 625/2,401 |
| ±4 ticks (33.3 ms) | 180/729 | 1,080/6,561 | 625/6,561 |
| ±6 ticks (50 ms) | 180/2,197 | 1,080/28,561 | 625/28,561 |

Both flippers now score the blue ramp at ticks 54–58. A slightly early shot at tick 53 used to score on the right. It now climbs partway on either side and rolls back toward the opposite flipper. This narrows the tolerance at ±25 ms, especially for four consecutive ramps. A player can catch the rollback and try again. The wider ranges include every earlier sequence. They measure how quickly errors accumulate over three or four consecutive shots from catches. A moving return will have different timings.

A separate sweep sampled 8,501 pulls at 0.1 ms intervals without further input. All scored and drained within 1,085 ticks (9.05 seconds). One needed automatic recovery. On paired runs, raising the indicated flipper after the skill award caught all 4,226 qualifying launches (2,648 left and 1,578 right).

Combining the 851 whole-millisecond pulls with neither, either or both flippers held produced 1,473 settled catches after 30 seconds. Each was released five ways, together or in either order with gaps of one and 15 ticks. Across all 7,365 releases both arms were down after four ticks and the ball drained within 126 ticks of the last release.

</details>

## Checks on the candidate

| Area | Result |
| --- | --- |
| Rust | `mise run rust` passed formatting, Clippy with warnings denied, Wasm compilation and 128 integration tests across seven subsystems. Wasm Clippy and `actionlint` also passed. A fresh extraction of the source ZIP passed both `mise run rust` and `mise run test-traces` offline. |
| Timing independence | `mise run test-traces` matched eight 720-tick openings and a 2,880-tick mission at three frame cadences. Native Rust and Wasm agreed on contacts, status, active shot, ball coordinates, elevation, rollback state and flipper heights on every tick. |
| Rank progression | The [one-ball replay](../crates/pinball-core/tests/cadence/flight.rs) matched at all 146 catches after shots. It reached Fleet Admiral in 63,966 ticks, collected the 5,000,000-point award for all eight Maelstrom stages and finished at 71,718,250. |
| All 17 missions | The one-ball climb covers six missions. [Branches from earned ranks](../crates/pinball-core/tests/cadence/routes.rs) and [Re-entry Training](../crates/pinball-core/tests/cadence/replay.rs) complete the set. Each mission has a route using only launching and flipper inputs. Some tests also cover optional nudges. No replay injects an award or a target hit. |
| Shot recommendations | A separate local simulation from a catch after accepting each mission followed the [advised shot timing](../app/src/guidance.rs) with matching gate inputs. All 17 finished in 101 shots combined. A second pass started Rescue and Black Hole Threat from 22 opening and partial-progress scenarios. All finished, including the far Orbit exit with only the top pink plate standing. These exact timings establish reachable routes. The UI was checked separately in the packaged browser tests. |
| Gate choices | [Ramp tests](../crates/pinball-core/tests/shots/ramp.rs) hit different Medal switches just before and after blue, shoot the ramp from either flipper and follow the return past the shooter lane. [Rallies](../crates/pinball-core/tests/missions/rally.rs) demonstrate two ways to finish Science after Target Practice, including a route with an exhausted right kickback. Only actual ball contacts advance the drop targets. Releasing the diverter during a gate drop leaves the chosen bank intact. |
| Mission carryover | [Drain tests](../crates/pinball-core/tests/missions/resume.rs) cover a lit selection, counted hits, lowered targets, a save, replay, extra and regular balls, expiry, tilt and game over. [Ranked missions](../crates/pinball-core/tests/ranked.rs) check progress through multiple stages. |
| Mobile launch | [Launch checks](../tools/check_launch.mjs) verified charging, cancellation and the ball leaving the shooter. They exercised a replaced pointer constructor, early loss of capture, touch without pointer delivery, simultaneous aim and launch, pressing the ball itself, Enter and click activation. An interrupted release canceled the pull. |
| Mobile audio | With audio creation blocked until release and file decoding denied, the [audio probe](../tools/check_launch.mjs) measured a signal at the output on launch, silence while muted, a chime on unmute and sound after a forced suspension. It checked session selection and release, a stalled context, retry, mute and both directions of the manual switch. With a working context, choosing clips played a WAV chime and a launch cue after leaving the Guide. The probe decoded the played clips and checked for nonzero samples. Physical speakers still need a device test. |
| Shot map | [Touch checks](../tools/check_touch.mjs) compare the ring drawn at the end of each of 17 right and 15 left examples against the intended contact. Returning to play preserved the score. All 32 passed at 320 × 568, 360 × 600, 390 × 844, 568 × 320 and 600 × 360. |
| [Red corner](corner.webp) | The [browser playthrough](../tools/check_missions.mjs) tracked the ball on the bend and across the gate. From a full plunge into a right catch, keyboard and touch hit the low, low, middle and high red plates in order, with a catch on the other flipper each time. The score reached 36,250. |
| Numbered pockets | A one-third-second right backhand into 2 lights the exit at 3. The packaged playthrough follows the hint, catches on the left and gets the same ball back after a short Orbit. It then shoots pocket 1 and flips the moving return. The old catch hint clears as the new shot heads up the table. A touch replay missed when waiting for the last few pixels at the tip. Pressing earlier on the approach passed with both input methods, including a separate check with an added 33 ms delay. |
| Packaged missions | [Keyboard and touch playthroughs](../tools/check_missions.mjs) use the painted ball at the three flipper marks. Each input method earned the three 500,000-point Cadet awards, reached Ensign and started Bug Hunt. A separate run with each method used both ramp exits, cleared nine Science targets and collected 750,000 on ball one at Cadet 15/18. |
| Cross-table shots | The packaged mission checks use both input methods to catch alternating blue ramp returns, finish Launch Training and catch the third skill switch on the left. A keyboard run catches short climbs from each side. Inputs fall in the middle of a physics step to keep the rounded browser clock clear of the boundary between a rollback and a completed shot. |
| Resuming a mission | In both packaged playthroughs, Re-entry Training survived a drain at 1/3. An upper lane on the next launch counted toward 2/3 and the last Orbit earned 500,000. |
| Two thumbs | [Touch checks](../tools/check_touch.mjs) observe arm position and pad color. They cover both lift orders, lifting together, moving off a pad, cancellation, fast replacement, two fingers on one pad, a held key, live play and rotation. Blocking a release on its way to the host reproduced a stuck arm in the previous build. The new build released only the lifted side. Losing both pointer releases cleared the touch holds when the last finger lifted. An interrupted launch canceled the pull. |
| Playfield nudges | The [physics test](../crates/pinball-core/tests/physics.rs) compares left, up and right nudges against an unassisted ball from the same launch. The [packaged touch checks](../tools/check_touch.mjs) verified the rail arrows, tilt warning and tilt while both pads were held. Tapping a margin, dragging across the table, sliding off a flipper, canceling and holding a finger through pause and resume produced no nudge. Both phone layouts passed. |
| Earlier input stress run at `0ea0136` | At 390 × 844, 12 gesture sequences ran ten times with ordinary input, five times each with signed pointer IDs or missing window starts, and four times each with shared IDs or only touch events. With TouchEvents suppressed, the same sequences ran four times each with signed, zero or missing IDs. All 480 ended with both arms down. A second finger on the same pad kept the arm up until its last release. |
| Browser | `mise run test-browser` checked keyboard, touch and mouse controls, catches and rolls, charge, tilt, pause, rotation, menus, key repeat, sound, page freeze, startup failure and recovery. After a tilt, charging with left held restored the left catch arrows and the next shot reached that flipper. Keyboard and touch each completed three balls offline across six launches, reached 130,500, restarted and restored records. Corrupt, oversized and inaccessible storage cases passed. |
| Static package | `mise run zip` ran the web build and included notices for 157 runtime dependencies. `mise run test-web` checked 14 entry resources, the Wasm paths and 70 compressed variants. All 117 archived site files matched the tested directory. After extraction the game launched, caught on the right, saved a drain and offered another launch with keyboard and touch. Both runs blocked network requests after page load. |

Chromium opened the packaged `/pinball/` page in fresh temporary profiles. Local loopback listeners were unavailable, so `PINBALL_TEST_PIPE=1` served the files through the debugging pipe at a synthetic HTTPS origin. All observed game requests remained under the project path. The normal test harness also supports an HTTP listener.

[Desktop](table.webp), [portrait](phone.webp) and [landscape](landscape.webp) captures show the new routes and live shot guidance. Additional display checks verified flipper motion, page fit and controls at least 44 × 44 CSS pixels. At 2× density the checks covered 890 × 580, 1024 × 768 and 1366 × 768 desktop windows and 768 × 1024 and 1024 × 768 tablets. At 3× density they covered 360 × 600 and 390 × 844 phones in both orientations.

At each of these nine sizes, a mouse click or touch on either side of a boundary between the middle and an outer third produced the expected rail arrows. Blank space above or beside the fitted table did not count toward tilt. In a separate 390 × 844 run, a full plunge without a nudge moved 19.1 units right and 57.6 units down over the sample. A left tap reduced the horizontal travel to 13.3, a right tap increased it to 25.6 and an up tap cut the fall to 48.9. X, period and Up changed travel in the same directions.

The [corner replay](../tools/check_missions.mjs) checks the painted ball at the expected hinge while both arms are raised. Short phone layouts show a shot hint in place of a side heading. The complete touch sequence passed at 390 × 844 with 3× density, 390 × 759 and 360 × 600 at 2×, and 320 × 568 at 3×. The full browser input suite also passed in Chromium headless shell 145.0.7632.6. The local Brave executable exited before loading the page in a fresh profile. The mobile checks used Chromium emulation. Physical Brave, Safari and Android testing is still open.

The offline shot guide contains 111 paths, one per reachable target and starting side. The exporter followed simulated ball positions through the contact tick. Its 59 timing rows matched the normal `targets` report. A standalone browser check selected every path at nine portrait, landscape, tablet and desktop sizes, checked the active diagram, its label and horizontal fit, and captured the layouts for review.

`ripwire-rs --quality-delta` reported zero blocking regressions and 32 advisories about repeated edits. With all 54 changed and new paths specified, `ripwire-rs --test-gate` returned 4. It associated 21 test paths and found no module-level gaps. It could not associate tests with 93 functions in unchanged files, including browser callbacks, game logic and test drivers. The static coverage gap remains. The Rust tests, simulations and browser playthroughs above check the observable paths.

The SHA-256 digest of the tested `Ion-Harbor-Pinball.zip` is `f5f0e6a067851bf022da436efaeb234bc7df38e40e67d35f8086a1a370cac5f0`. Check each release archive directly because independently built Wasm can produce different hashes.

## Frame timing

`mise run test-timing` sampled each layout for 60 seconds during play. The observer reads the lower edge of each moving flipper after an input and records intervals between animation frames.

| Emulated display | Intervals | Frame p95 | Longest interval | Inputs | First motion p95 | Maximum sampled frames |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Desktop 1280 × 720 | 3,600 | 16.70 ms | 16.80 ms | 187 key presses | 33.10 ms | 2 |
| Touch 390 × 844 | 3,600 | 16.70 ms | 16.80 ms | 163 touches | 36.30 ms | 2 |

Both runs ended with zero pending inputs. Every measured press moved an arm within two sampled frames. The clock starts when Chromium receives the event. Both frame interval measurements met the 20 ms target at the 95th percentile. Simulation catch-up is capped at 50 ms per frame. Measuring the full delay from a finger touching the glass to a displayed flip still requires a device test.

An earlier desktop run overlapped an offline Rust build. The 95th percentile was 16.80 ms, with one interval as long as 333.40 ms. No interval this long recurred in the two runs above with the compiler idle. These runs do not establish the cause of the delay.

## Release checklist

Record the release commit, build URL, OS, browser version, hardware, orientation, refresh rate and pass or failure for each check.

- [ ] Confirm the public repository and pushed commit. Run the workflow on a pull request and the default branch. Verify the pull request cannot deploy.
- [ ] Review the [public identity and notices](provenance.md) including generated runtime data. Retain the approved artifact and its commit.
- [ ] Read the build ID below Key bindings and in the phone Guide. Check that it matches the release commit. Check the single zero on a new game and the grouped score after a launch.
- [ ] Check the left and right returns. Watch the ball roll over the lowered flipper, catch it with an early hold and flip on the move. Try both a weak and a clean ramp shot.
- [ ] At full charge with both flippers down, release and hold right. Watch the bend and the bank off the upper red plate. Catch right and try the low red backhand, then try the left shot between blue and purple. Check all three red plates on a ramp with both raised.
- [ ] On a 60 Hz desktop, check frame pacing, flipper response, real tab switching with both flippers or the plunger held, and explicit resume. Test a small window and resize during play.
- [ ] On a physical iPhone in current Safari, play an entire game with touch in both orientations. Check the minimum usable viewport, safe areas, dual hold and release, cancellation, app switching, rotation, menu navigation, sound, restart and the score list. Measure contact to visible flip against the two-frame goal.
- [ ] On the affected phone in Brave with its usual privacy settings, try a quick tap and a full charge on the launch pad, hold a flipper to aim and try the ball in the shooter lane. Check that Menu and Pause respond. Confirm that each pad lights up, the arm stays raised, the percentage and rail lights change during a hold and the ball moves on release.
- [ ] In Safari and Brave on iOS, listen for launch, flipper, mute and unmute. In the Guide, test both automatic sound and audio clips when the choice appears. Listen for each chime. Switch apps, resume and repeat with the silent switch in both positions.
- [ ] On each phone, hold both pads with a live ball, lift either thumb first, lift both together and quickly replace one thumb. Check the moving arms and the pad colors. Repeat after rotation and an app switch.
- [ ] In both orientations, tap all three parts of the table while holding both flippers. Verify the left, up and right arrows, the second-nudge warning and the third-nudge tilt. Check that sliding in from a pad and canceling a touch never nudge the ball.
- [ ] Launch left into Target Practice, then try an angled blue shot from the right. Check the return chevrons and visible objective near the flippers. Continue a partly completed mission on the next ball and verify the same stage and count before launch.
- [ ] At 11 seconds, find the green arrows on the ramp and check that the launch ramp opens immediately in the shot map. Check the blade and the cues again with Reduce Motion. The optional strip above Orbit should stay quiet.
- [ ] Wait for low fuel on each flipper. Release and flip on blue. Check for 33 seconds at the spinner before choosing a return. Try a short climb and verify no refill. Tap the right tip for the far lanes and the left tip for the left hazards. Catch on the shooting side.
- [ ] Repeat on a physical Android phone in current Chrome. Record the same observations and latency.
- [ ] Publish the browser build with GitHub Actions as the Pages source and `PINBALL_RELEASE_READY` set to `true`. Physical phone checks are not a publication gate for the browser build.
- [ ] Smoke the published HTTPS project path in current desktop Chrome, Firefox and Safari. Check first load and reload, asset URLs, a disconnected game, local records, and recovery from failed startup.

If a deployment regresses, disable publication while investigating and redeploy the known-good commit after verification. Preserve the existing local record key.
