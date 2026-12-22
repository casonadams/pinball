# Ion Harbor Pinball verification

## Local candidate

The 2026-12-22 UTC working tree is based on `553ab41`. The checks used macOS 26.6.2 on arm64, Rust 1.100.1, NSH 0.10.1, Node 26.13.1 and Chromium headless shell 151.0.7922.34. The builds and measurements below are local. Public visibility, the live Pages deployment and physical phones still need verification.

## Playability

The [opening comparison](../crates/pinball-core/examples/openings.rs) uses the same player inputs and stopping rules as the review of `553ab41`. Run `cargo run --release --locked -p pinball-core --example openings` to check the current table.

| 9,361 openings without nudges | Ordinary Cadet missions started | Made progress | Completed | Drained within 2.75 s of starting |
| --- | ---: | ---: | ---: | ---: |
| Reviewed build | 1,633 | 0 | 0 | 1,633 |
| Current table | 6,737 | 4,910 | 2,579 | 35 |

The script varies the pull from 0 through 850 ms and the first flip height from 390 through 440 in steps of five. It checks the descending ball every two ticks, presses the nearer arm for 14 ticks, waits at least 30 ticks between presses and varies the subsequent trigger height using a fixed seed. Each opening ends at the first drain, expiry, completed mission, Science start or 60 seconds. These counts measure one repeatable play style. Human players will have different results.

A separate sweep sampled 8,501 pulls in 0.1 ms steps without further input. Every ball scored and drained within 30 seconds. None needed automatic recovery. In paired runs, all 4,226 skill pulls could be caught by raising the near flipper as the ball approached. The [physics tests](../crates/pinball-core/tests/physics.rs) cover the old 831 ms scoring loop, passive rolls, timed strokes, catches, launch rails and outlane returns.

A second check paired all 851 whole-millisecond pulls with neither arm, one arm or both held. After 30 seconds the only balls still live were 1,414 deliberate catches. Each catch was released five ways, together or in either order with gaps of one and 15 ticks. Across all 7,070 releases both arms were down after four ticks and the ball drained within 119 ticks of the last release.

## Checks on the candidate

| Area | Result |
| --- | --- |
| Rust | `mise run rust` passed formatting, Clippy with warnings denied, Wasm compilation and 83 integration tests across seven subsystems. Wasm Clippy and `actionlint` also passed. |
| Timing independence | `mise run test-traces` matched seven 720-tick openings and a 2,160-tick mission at three frame cadences. Native Rust and Wasm agreed on contacts, status, active shot, ball coordinates and flipper heights on every tick. |
| Rank progression | The [one-ball replay](../crates/pinball-core/tests/cadence/flight.rs) matched at all 137 catches after shots. It reached Fleet Admiral in 62,145 ticks, collected the 5,000,000-point award for all eight Maelstrom stages and finished at 71,111,250. |
| All 17 missions | The one-ball climb cleared six different missions. From earned ranks, [ten alternate paths](../crates/pinball-core/tests/cadence/routes.rs) drain, relaunch and finish other missions using flippers and nudges. [Re-entry Training](../crates/pinball-core/tests/cadence/replay.rs) completes the set. No replay injects a score, target contact or rank. The [mission](../crates/pinball-core/tests/missions.rs) and [rank](../crates/pinball-core/tests/ranked.rs) suites check the rules separately. |
| Gate choices | [Ramp tests](../crates/pinball-core/tests/shots/ramp.rs) use three release timings. [Rallies](../crates/pinball-core/tests/missions/rally.rs) demonstrate two ways to finish Science after Target Practice, including a route with an exhausted right kickback. Only actual ball contacts advance the drop targets. |
| Packaged missions | [Keyboard and touch playthroughs](../tools/check_missions.mjs) use the painted ball at the three flipper marks. Each input method earned the three 500,000-point Cadet awards, reached Ensign and started Bug Hunt. A separate run with each method used both ramp exits, cleared nine Science targets and collected 750,000 on ball one at Cadet 15/18. |
| Two thumbs | [Touch checks](../tools/check_touch.mjs) observe arm position and pad color. They cover both lift orders, lifting together, moving off a pad, cancellation, fast replacement, two fingers on one pad, a held key, live play and rotation. Blocking a release on its way to the host reproduced a stuck arm in the previous build. The new build released only the lifted side. Losing both pointer releases cleared the touch holds when the last finger lifted. An interrupted launch canceled the pull. |
| Playfield nudges | The [physics test](../crates/pinball-core/tests/physics.rs) compares left, up and right nudges against an unassisted ball from the same launch. The [packaged touch checks](../tools/check_touch.mjs) verified the rail arrows, tilt warning and tilt while both pads were held. Tapping a margin, dragging across the table, sliding off a flipper, canceling and holding a finger through pause and resume produced no nudge. Both phone layouts passed. |
| Stress run | In an additional 390 × 844 touch run, all 12 gesture sequences repeated ten times ended with both flippers down. A second finger on the same pad kept its arm up until the last release. This exercises Chromium touch emulation. |
| Browser | `mise run test-browser` checked keyboard, touch and mouse controls, catches and rolls, charge, tilt, pause, rotation, menus, key repeat, sound, page freeze, startup failure and recovery. Keyboard and touch each completed three balls offline across six launches, reached 96,000, restarted and restored records. Corrupt, oversized and inaccessible storage cases passed. |
| Static package | `mise run zip` ran the web build and included notices for 156 runtime dependencies. `mise run test-web` checked 14 entry resources, the Wasm paths and 70 compressed variants. All 117 archived site files matched the tested directory. |

Chromium opened the packaged `/pinball/` page in fresh temporary profiles. Local loopback listeners were unavailable, so `PINBALL_TEST_PIPE=1` served the files through the debugging pipe at a synthetic HTTPS origin. All observed game requests remained under the project path. The normal test harness also supports an HTTP listener.

[Desktop](table.webp), [portrait](phone.webp) and [landscape](landscape.webp) captures show the new routes and live shot guidance. Additional display checks verified flipper motion, page fit and controls at least 44 × 44 CSS pixels. At 2× density the checks covered 890 × 580, 1024 × 768 and 1366 × 768 desktop windows and 768 × 1024 and 1024 × 768 tablets. At 3× density they covered 360 × 600 and 390 × 844 phones in both orientations.

At each of these nine sizes, a mouse click or touch on either side of a boundary between the middle and an outer third produced the expected rail arrows. Blank space above or beside the fitted table did not count toward tilt. In a separate 390 × 844 run, tracking the ball across the upper playfield showed the same direction of change for each table tap and its matching key.

`ripwire-rs --quality-delta` reported no blocking regressions. The test gate flagged 15 paths it could not associate with tests in rendering, record loading and the frame measurement tool. The packaged browser runs, screenshots and timing measurements exercise those paths.

The SHA-256 digest of the tested `Ion-Harbor-Pinball.zip` is `c95cabfa5684af2880a2c6dccb7fe679e48d47383c3e9f6a9e2745ef5c79574b`. Check each release archive directly because independently built Wasm can produce different hashes.

## Frame timing

`mise run test-timing` sampled each layout for 60 seconds during play. The observer reads the lower edge of each moving flipper after an input and records intervals between animation frames.

| Emulated display | Intervals | Frame p95 | Longest interval | Inputs | First motion p95 | Maximum sampled frames |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Desktop 1280 × 720 | 3,597 | 16.80 ms | 50.10 ms | 177 keys | 33.60 ms | 2 |
| Touch 390 × 844 | 3,595 | 16.80 ms | 99.90 ms | 157 touches | 35.30 ms | 2 |
| Touch 390 × 844 repeat | 3,593 | 16.70 ms | 83.20 ms | 156 touches | 36.00 ms | 2 |

Every run ended with zero pending inputs. The clock starts when Chromium receives the event. The touch runs met the two-frame response goal but had occasional long frame intervals. Simulation catch-up is capped at 50 ms per frame. Physical touch sampling, compositing and panel scanout still require a device test.

A third 60-second phone run logged pending presses and browser long tasks during frame gaps. The longest interval was 33.30 ms, with no press pending during that gap. All 159 touches moved the flipper within two sampled frames. The earlier 83–100 ms intervals did not recur in this run, so their cause remains unconfirmed.

## Release checklist

Record the release commit, build URL, OS, browser version, hardware, orientation, refresh rate and pass or failure for each check.

- [ ] Confirm the public repository and pushed commit. Run the workflow on a pull request and the default branch. Verify the pull request cannot deploy.
- [ ] Review the [public identity and notices](provenance.md) including generated runtime data. Retain the approved artifact and its commit.
- [ ] On a 60 Hz desktop, check frame pacing, flipper response, real tab switching with both flippers or the plunger held, and explicit resume. Test a small window and resize during play.
- [ ] On a physical iPhone in current Safari, play an entire game with touch in both orientations. Check the minimum usable viewport, safe areas, dual hold and release, cancellation, app switching, rotation, menu navigation, sound, restart and the score list. Measure contact to visible flip against the two-frame goal.
- [ ] On each phone, hold both pads with a live ball, lift either thumb first, lift both together and quickly replace one thumb. Check the moving arms and the pad colors. Repeat after rotation and an app switch.
- [ ] In both orientations, tap all three parts of the table while holding both flippers. Verify the left, up and right arrows, the second-nudge warning and the third-nudge tilt. Check that sliding in from a pad and canceling a touch never nudge the ball.
- [ ] Repeat on a physical Android phone in current Chrome. Record the same observations and latency.
- [ ] Publish the browser build with GitHub Actions as the Pages source and `PINBALL_RELEASE_READY` set to `true`. Physical phone checks are not a publication gate for the browser build.
- [ ] Smoke the published HTTPS project path in current desktop Chrome, Firefox and Safari. Check first load and reload, asset URLs, a disconnected game, local records, and recovery from failed startup.

If a deployment regresses, disable publication while investigating and redeploy the known-good commit after verification. Preserve the existing local record key.
