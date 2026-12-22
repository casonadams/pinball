# Ion Harbor Pinball verification

## Local candidate

The 2026-12-22 UTC working tree is based on `ac5ba66`. The checks used macOS 26.6.2 on arm64, Rust 1.100.1, NSH 0.10.1, Node 26.13.1 and Chromium headless shell 151.0.7922.34. The builds and measurements below are local. Public visibility, the live Pages deployment and physical phones still need verification.

## Shot variety

At the lower ends of the slingshots, the clear span for the center of a 12-unit ball increased from 97 to 184 units. The slingshot centers are 208 units apart there, with six units of rubber and six units of ball radius on either side. The main bed across that area widened from 300 to 384 units. The shooter occupies its own 26-unit strip. The flipper pivots moved from y = 430 to 520 and the bed grew from 500 to 590 units long. Ball diameter and flipper length stayed fixed.

The comparisons cover three highly rated games in the [Pinside community rankings](https://pinside.com/pinball/top-100) and a [best seller documented by the Pacific Pinball Museum](https://www.pbs.org/wgbh/roadshow/appraisals/field-trip-pacific-pinball-museum/). The useful question for each was what a player could aim for, what happens on a miss and where to prepare for the next shot. The published guides give no common target rate for pocket entries.

- In [Attack from Mars](https://www.pinball.org/rules/attackfrommars2.html) the entry gate and the switch for a made ramp are separate. A strong shot returns to a known flipper. Ion Harbor measures the approach along the rail, carries speed up a slope and scores once at the crest.
- The left ramp on [Medieval Madness](https://www.pinball.org/rules/medievalmadness.html) gives a missed shot a route toward the other flipper. Here a short climb reverses down the same track. The guide identifies the receiving arm. A slight downhill grade beyond the Orbit crest keeps a marginal success moving through the gate.
- [Stern’s Godzilla rules](https://www.sternpinball.com/wp-content/uploads/2022/06/Godzilla-Rulesheet.pdf#page=14) describe setting up a scoop shot from a catch. Its [play guide](https://www.kineticist.com/news/godzilla-pinball-tutorial) distinguishes short shots above the slings from the longer routes. All three numbered pockets here have a backhand from a catch. A fast ball crossing a narrow section of the opening can skip past the rim and continue to the upper field.
- In [The Addams Family](https://pinball.org/rules/addamsfamily.html) the center ramp can light a follow-up shot and feed the ball down the right inlane. In Ion Harbor the blue ramp starts a selected mission and normally sets up a right catch. The HUD names the next shot. When a numbered pocket redirects the ball, arrows show the actual exit and the hint names the receiving flipper.

### How the ball gets there

The [flipper model](../crates/pinball-core/src/flippers.rs) separates the swing from the held position, a distinction also described in the [Visual Pinball Engine guide](https://docs.visualpinball.org/creators-guide/manual/mechanisms/flippers.html). The face sweeps in four 120 Hz ticks. Contact farther out on the arm has more surface speed. Only an upstroke can power the ball. The blue and tip marks illustrate the result of the motion. They never steer the ball.

The [rail model](../crates/pinball-core/src/shots/tracks.rs) projects the incoming velocity along the entrance, subtracts energy for a glancing contact and uses the same height profile as the artwork. For a solid sphere [rolling without slipping](https://openstax.org/books/university-physics-volume-1/pages/11-1-rolling-motion), translation gets a factor of 5/7 of the downhill acceleration. The table pitch is already included in the playfield gravity. The game adds drag and uses free fall at an open gate. For a numbered pocket it estimates the time over the opening from the chord of the shot. A ball needs enough time to fall one unit past the lip. These are game-scale approximations.

The [shot tests](../crates/pinball-core/tests/shots/approaches.rs) use real launches and presses. From a settled catch both blue ramp shots work at ticks 54–58 after release. The right Orbit and left Hyperspace work at ticks 70–74. These five tested timings cover a frame either side of the mark at 60 Hz. A side pocket accepts ticks 29–31. The upper pocket is more demanding. The left backhand works at ticks 35 and 36. On the right, tick 68 slips past its rim, 69 makes the pocket and 70 reaches Orbit. The [shot map](shot-map.webp) lets a player compare the wide lane, the pocket and a center Orbit at tick 72 while paused.

### Two shots to try on both tables

Launch at full charge with neither flipper held. Hold right until the ball settles. Release right, wait the indicated time and press right again. Start fresh for each shot. These results matched in the simulator and in recordings of the two packaged games with keyboard input.

| Delay from release | Previous table at `ac5ba66` | Current table |
| --- | --- | --- |
| 46 ticks, about 383 ms | Enters the launch ramp | Passes the ramp and reaches the upper bumpers |
| 62 ticks, about 517 ms | Falls into pocket 1 | Travels up the left side to the top rail |

The side-by-side recording uses the same drawing scale of 1.5 CSS pixels per table unit and lines up the flipper pivots vertically. It plays at half speed. The previous game is on the left, the wider table on the right. The sounds are the game's synthesized cues timed to the recorded events.

### Route measurements

Run `cargo run --release --locked -p pinball-core --example openings -- --routes` for the [route comparison](../crates/pinball-core/examples/openings/routes.rs). Both versions used the same [controller](../crates/pinball-core/examples/openings.rs) compiled against each core. Pulls span 0 through 850 ms in whole milliseconds. Eleven first-flip thresholds range from 40 units above to 10 below the pivot. Every two ticks the controller checks for a descending ball, presses the nearer arm for 14 ticks and waits at least 30 ticks between presses. Subsequent trigger heights use a fixed seed. No nudges are used. Each route run ends on the first drain or after 60 seconds, including time after mission awards.

| 9,361 first balls per version | Previous table at `ac5ba66` | Current table |
| --- | ---: | ---: |
| Minutes sampled | 6,896.21 | 7,224.40 |
| Mean time per opening | 44.20 s | 46.31 s |
| Mean time outside rails and pockets | 33.15 s | 40.33 s |
| Time on rails or in pockets | 25.01% | 12.90% |
| Ascents measured | 283,335 | 206,892 |
| Median clear height above the pivot | 130.1 | 275.4 |
| Reached 200 units above the pivot | 44,220 (15.61%) | 158,428 (76.58%) |
| Reached the upper third | 22,919 (8.09%) | 71,636 (34.62%) |
| Numbered pockets per minute | 10.88 | 1.33 |
| Rail entries per minute | 12.70 | 6.38 |
| Rail awards per minute | 12.70 | 4.53 |
| Launch ramp awards per minute | 6.83 | 2.54 |
| Orbit awards per minute | 1.88 | 1.01 |
| Hyperspace awards per minute | 3.99 | 0.97 |
| Repeated rail awards per minute | 3.28 | 0.40 |
| Target hits per minute | 45.08 | 38.00 |
| Bumper hits per minute | 23.09 | 18.51 |

An ascent starts if a free ball clears 44 units above the pivot within 26 ticks of a press. It ends when the ball turns downward, enters a track or pocket, or hits a target, bumper or sling. Spinners and flat switches let the shot continue. The measurement records the greatest height above the pivot. The percentages use qualifying ascents as the denominator. A repeat means the same rail scored twice without a different shot, target or bumper between.

### Repeated visits to the numbered pockets

The same route run also counts visits per first ball. Two entries into any numbered pockets form a close pair when they are at most three seconds apart. Four or more visits in succession with each gap at most three seconds count as a streak. This threshold measures repetition and has no effect on the rules.

| Out of 9,361 first balls | Previous table | Current table |
| --- | ---: | ---: |
| Balls with zero visits | 892 | 3,754 |
| Balls with exactly one visit | 462 | 2,996 |
| Median visits per ball | 9 | 1 |
| Visits per ball at the 95th percentile | 16 | 3 |
| Most visits on one ball | 25 | 8 |
| Close pairs across all balls | 31,225 | 797 |
| Balls with a streak of four or more | 2,604 (27.8%) | 4 (0.04%) |

### What happens if you always flip at the same point?

Run `cargo run --release --locked -p pinball-core --example openings -- --steady` for a stricter check. The controller keeps the same trigger height for the whole ball. It covers 51 heights at one-unit intervals and 51 pulls at 17 ms intervals. Everything else follows the route run above.

| Out of 2,601 first balls | Previous table | Current table |
| --- | ---: | ---: |
| Numbered pocket visits per minute | 7.18 | 1.28 |
| Median visits per ball | 2 | 0 |
| Visits per ball at the 95th percentile | 22 | 5 |
| Most visits on one ball | 63 | 10 |
| Balls with a streak of four or more | 423 | 0 |

During tuning, mirrored ejectors still produced a loop between 1 and 2 on a late flip. Both kickers now have about the same speed, with 1 aimed down the left guide and 2 onto the right flipper face. A [regression test](../crates/pinball-core/tests/shots/approaches.rs) uses the same late flip to send the ball past 2 and up to the right hazard bank. A held flipper can still catch the return, and a deliberate repeat still scores. The game uses no cooldown or random rejection to break a streak.

A separate local check started with four pocket shots. From each one it tried 209 trigger heights between 480 and 532 and every starting offset for input every one, two, three or four ticks. Of these 8,360 returns, 7,982 stopped at one visit, 360 reached two and 18 reached three before a drain or a gap longer than three seconds. This samples specific timing patterns. Other patterns can still make consecutive pockets.

## Playability

Run the same command without `-- --routes` to measure ordinary starter missions. This run stops on the first drain, expiry, completed mission, Science start or 60 seconds.

| 9,361 openings per version | Started | Made progress | Completed | Drained within 2.75 s of starting |
| --- | ---: | ---: | ---: | ---: |
| Previous table at `ac5ba66` | 6,515 | 5,182 | 2,719 | 33 |
| Current table | 4,623 | 2,649 | 618 | 7 |

There is a tradeoff. Longer clear shots and fewer automatic rail awards make it harder to advance by repeatedly flipping at a descending ball. This controller never sets up a catch or aims for the next objective. The guided runs below show what is achievable with aimed shots. Neither measurement estimates the success rate of human players.

For a complementary test, run `cargo run --release --locked -p pinball-core --example openings -- --aimed`. The [aimed controller](../crates/pinball-core/examples/openings/aimed.rs) uses a full plunger and the appropriate opening flipper. It catches on the right, then aims for the ramp at tick 56 and Orbit at tick 72 as needed. Each press varies independently over every integer tick in the stated range. A successful sequence earns 500,000 mission points and catches the return after every shot. A missed catch or failed award ends the attempt without a recovery shot.

| Press tolerance around each mark | Target Practice | Re-entry Training | Launch Training |
| --- | ---: | ---: | ---: |
| ±2 ticks (16.7 ms) | 125/125 | 625/625 | 625/625 |
| ±3 ticks (25 ms) | 216/343 | 1,296/2,401 | 1,296/2,401 |
| ±4 ticks (33.3 ms) | 216/729 | 1,296/6,561 | 1,296/6,561 |
| ±6 ticks (50 ms) | 216/2,197 | 1,296/28,561 | 1,296/28,561 |

The wider ranges include every earlier sequence. They measure how quickly errors accumulate over three or four consecutive shots from catches. A moving return will have different timings.

A separate sweep sampled 8,501 pulls at 0.1 ms intervals without further input. All scored and drained within 1,085 ticks (9.05 seconds). One needed automatic recovery. On paired runs, raising the right flipper after the skill award caught all 4,226 qualifying launches.

Combining the 851 whole-millisecond pulls with neither, either or both flippers held produced 1,473 settled catches after 30 seconds. Each was released five ways, together or in either order with gaps of one and 15 ticks. Across all 7,365 releases both arms were down after four ticks and the ball drained within 126 ticks of the last release.

## Checks on the candidate

| Area | Result |
| --- | --- |
| Rust | `mise run rust` passed formatting, Clippy with warnings denied, Wasm compilation and 99 integration tests across seven subsystems. Wasm Clippy and `actionlint` also passed. |
| Timing independence | `mise run test-traces` matched eight 720-tick openings and a 2,880-tick mission at three frame cadences. Native Rust and Wasm agreed on contacts, status, active shot, ball coordinates, elevation, rollback state and flipper heights on every tick. |
| Rank progression | The [one-ball replay](../crates/pinball-core/tests/cadence/flight.rs) matched at all 146 catches after shots. It reached Fleet Admiral in 62,921 ticks, collected the 5,000,000-point award for all eight Maelstrom stages and finished at 71,581,250. |
| All 17 missions | The one-ball climb cleared six different missions. From earned ranks, [ten alternate paths](../crates/pinball-core/tests/cadence/routes.rs) drain, relaunch and finish other missions using flippers and nudges. [Re-entry Training](../crates/pinball-core/tests/cadence/replay.rs) completes the set. No replay injects a score, target contact or rank. The [mission](../crates/pinball-core/tests/missions.rs) and [rank](../crates/pinball-core/tests/ranked.rs) suites check the rules separately. |
| Gate choices | [Ramp tests](../crates/pinball-core/tests/shots/ramp.rs) hit different Medal switches just before and after blue, shoot the ramp from either flipper and follow the return past the shooter lane. [Rallies](../crates/pinball-core/tests/missions/rally.rs) demonstrate two ways to finish Science after Target Practice, including a route with an exhausted right kickback. Only actual ball contacts advance the drop targets. Releasing the diverter during a gate drop leaves the chosen bank intact. |
| Mobile launch | [Launch checks](../tools/check_launch.mjs) verified charging, cancellation and the ball leaving the shooter. They exercised a replaced pointer constructor, early loss of capture, touch without pointer delivery, simultaneous aim and launch, pressing the ball itself, Enter and click activation. An interrupted release canceled the pull. |
| Mobile audio | With audio creation blocked until release and file decoding denied, the [audio probe](../tools/check_launch.mjs) measured a signal at the output on launch, silence while muted, a chime on unmute and sound after a forced suspension. It checked session selection and release, a stalled context, retry, mute and both directions of the manual switch. With a working context, choosing clips played a WAV chime and a launch cue after leaving the Guide. The probe decoded the played clips and checked for nonzero samples. Physical speakers still need a device test. |
| Shot map | [Touch checks](../tools/check_touch.mjs) selected both sides and compared the drawn endpoint for each of the twelve timings with the intended playfield feature. Returning to play preserved the score. |
| Numbered pockets | A quarter-second right backhand into 2 lights the exit at 3. The packaged playthrough follows the hint, catches on the left and gets the same ball back after a short Orbit. It then shoots pocket 1 and flips the moving return. The old catch hint clears as the new shot heads up the table. |
| Packaged missions | [Keyboard and touch playthroughs](../tools/check_missions.mjs) use the painted ball at the three flipper marks. Each input method earned the three 500,000-point Cadet awards, reached Ensign and started Bug Hunt. A separate run with each method used both ramp exits, cleared nine Science targets and collected 750,000 on ball one at Cadet 15/18. |
| Two thumbs | [Touch checks](../tools/check_touch.mjs) observe arm position and pad color. They cover both lift orders, lifting together, moving off a pad, cancellation, fast replacement, two fingers on one pad, a held key, live play and rotation. Blocking a release on its way to the host reproduced a stuck arm in the previous build. The new build released only the lifted side. Losing both pointer releases cleared the touch holds when the last finger lifted. An interrupted launch canceled the pull. |
| Playfield nudges | The [physics test](../crates/pinball-core/tests/physics.rs) compares left, up and right nudges against an unassisted ball from the same launch. The [packaged touch checks](../tools/check_touch.mjs) verified the rail arrows, tilt warning and tilt while both pads were held. Tapping a margin, dragging across the table, sliding off a flipper, canceling and holding a finger through pause and resume produced no nudge. Both phone layouts passed. |
| Stress run | In an additional 390 × 844 touch run, all 12 gesture sequences repeated ten times ended with both flippers down. A second finger on the same pad kept its arm up until the last release. This exercises Chromium touch emulation. |
| Browser | `mise run test-browser` checked keyboard, touch and mouse controls, catches and rolls, charge, tilt, pause, rotation, menus, key repeat, sound, page freeze, startup failure and recovery. Keyboard and touch each completed three balls offline across six launches, reached 112,500, restarted and restored records. Corrupt, oversized and inaccessible storage cases passed. |
| Static package | `mise run zip` ran the web build and included notices for 157 runtime dependencies. `mise run test-web` checked 14 entry resources, the Wasm paths and 70 compressed variants. All 117 archived site files matched the tested directory. |

Chromium opened the packaged `/pinball/` page in fresh temporary profiles. Local loopback listeners were unavailable, so `PINBALL_TEST_PIPE=1` served the files through the debugging pipe at a synthetic HTTPS origin. All observed game requests remained under the project path. The normal test harness also supports an HTTP listener.

[Desktop](table.webp), [portrait](phone.webp) and [landscape](landscape.webp) captures show the new routes and live shot guidance. Additional display checks verified flipper motion, page fit and controls at least 44 × 44 CSS pixels. At 2× density the checks covered 890 × 580, 1024 × 768 and 1366 × 768 desktop windows and 768 × 1024 and 1024 × 768 tablets. At 3× density they covered 360 × 600 and 390 × 844 phones in both orientations.

At each of these nine sizes, a mouse click or touch on either side of a boundary between the middle and an outer third produced the expected rail arrows. Blank space above or beside the fitted table did not count toward tilt. In a separate 390 × 844 run, tracking the ball across the upper playfield showed the same direction of change for each table tap and its matching key.

`ripwire-rs --quality-delta` reported no blocking regressions. Of 65 minor findings, 64 concerned recent edits across 27 files. One concerned the length of the table fixture list. With all 67 changed and new paths specified, `ripwire-rs --test-gate` returned 4. It could not associate 34 functions and one module with tests. These include canvas drawing, pointer handling, mission rules and the browser checks themselves. The mission replays, packaged browser runs, screenshots and timing measurements provide additional coverage.

The SHA-256 digest of the tested `Ion-Harbor-Pinball.zip` is `f3d999776c253295a0f8ae774c78f0612391f949258e8ba910998d381dbcfe9a`. Check each release archive directly because independently built Wasm can produce different hashes.

## Frame timing

`mise run test-timing` sampled each layout for 60 seconds during play. The observer reads the lower edge of each moving flipper after an input and records intervals between animation frames.

| Emulated display | Intervals | Frame p95 | Longest interval | Inputs | First motion p95 | Maximum sampled frames |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Desktop 1280 × 720 | 3,588 | 16.70 ms | 66.70 ms | 185 keys | 34.30 ms | 2 |
| Touch 390 × 844 | 3,587 | 16.80 ms | 66.70 ms | 159 touches | 35.70 ms | 2 |

Both runs ended with zero pending inputs. Every measured press moved an arm within two sampled frames. The clock starts when Chromium receives the event. Frame intervals occasionally exceeded the 20 ms target for the 95th percentile. Simulation catch-up is capped at 50 ms per frame. Physical touch sampling, compositing and panel scanout still require a device test.

## Release checklist

Record the release commit, build URL, OS, browser version, hardware, orientation, refresh rate and pass or failure for each check.

- [ ] Confirm the public repository and pushed commit. Run the workflow on a pull request and the default branch. Verify the pull request cannot deploy.
- [ ] Review the [public identity and notices](provenance.md) including generated runtime data. Retain the approved artifact and its commit.
- [ ] On a 60 Hz desktop, check frame pacing, flipper response, real tab switching with both flippers or the plunger held, and explicit resume. Test a small window and resize during play.
- [ ] On a physical iPhone in current Safari, play an entire game with touch in both orientations. Check the minimum usable viewport, safe areas, dual hold and release, cancellation, app switching, rotation, menu navigation, sound, restart and the score list. Measure contact to visible flip against the two-frame goal.
- [ ] On the affected phone in Brave with its usual privacy settings, try a quick tap and a full charge on the launch pad, hold a flipper to aim and try the ball in the shooter lane. Confirm that the percentage and rail lights change during a hold and the ball moves on release.
- [ ] In Safari and Brave on iOS, listen for launch, flipper, mute and unmute. In the Guide, test both automatic sound and audio clips when the choice appears. Listen for each chime. Switch apps, resume and repeat with the silent switch in both positions.
- [ ] On each phone, hold both pads with a live ball, lift either thumb first, lift both together and quickly replace one thumb. Check the moving arms and the pad colors. Repeat after rotation and an app switch.
- [ ] In both orientations, tap all three parts of the table while holding both flippers. Verify the left, up and right arrows, the second-nudge warning and the third-nudge tilt. Check that sliding in from a pad and canceling a touch never nudge the ball.
- [ ] Repeat on a physical Android phone in current Chrome. Record the same observations and latency.
- [ ] Publish the browser build with GitHub Actions as the Pages source and `PINBALL_RELEASE_READY` set to `true`. Physical phone checks are not a publication gate for the browser build.
- [ ] Smoke the published HTTPS project path in current desktop Chrome, Firefox and Safari. Check first load and reload, asset URLs, a disconnected game, local records, and recovery from failed startup.

If a deployment regresses, disable publication while investigating and redeploy the known-good commit after verification. Preserve the existing local record key.
