# Ion Harbor Pinball verification

## Local candidate

Checked on 2026-12-21 UTC using macOS 26.6.2 on arm64, Rust 1.100.1, NSH 0.10.1, Node 26.13.1 and Chromium headless shell 151.0.7922.34. The release switch is off.

| Area | Evidence |
| --- | --- |
| Rust | `mise run rust` checks formatting, Clippy with warnings denied, Wasm compilation, and 58 integration tests across seven subsystems. |
| Determinism | `mise run test-traces` compares the complete public status, active shot, ball position and both flipper heights for every tick. Seven 720-tick replays match exactly in native and Wasm builds at three frame cadences. |
| Playfield | [Physics](../crates/pinball-core/tests/physics.rs) and [shot tests](../crates/pinball-core/tests/shots.rs) cover the plunger, passive rolls, catches on both sides, timed shots near the pivot and tip, a missed flip, recovery from a wedge, both elevated paths, pockets, all six fuel switches and a live ramp reflex. |
| Missions | [Missions](../crates/pinball-core/tests/missions.rs) and [rank progression](../crates/pinball-core/tests/ranked.rs) cover objectives, lamp guidance, expiry, refueling and rank transitions. The table trace starts Target Practice. Higher-rank tests feed rule events directly. |
| Scoring | [Scoring](../crates/pinball-core/tests/scoring.rs) and [bonuses](../crates/pinball-core/tests/bonuses.rs) exercise award boundaries, multipliers, tilt, protection, earned replays, extra balls and crash bonus settlement. A repeated full-power shot can only trigger one automatic save per ball. |
| Static package | `mise run web` generates the static site and notices for 156 web dependencies. `mise run test-web` checks the entry, 14 resources, runtime inventory, Wasm build paths and 70 gzip and Brotli variants. `mise run zip` verifies all 117 site files after archiving. `actionlint` checks the workflow. |
| Desktop | [Packaged browser tests](../tools/check_browser.mjs) exercise both painted flippers, keyboard navigation and focus, mouse launch, charge cancellation, interruption, key repeat, tilt, audio, live resizing, pausing and recovery from blocked Wasm. |
| Storage | Chromium restores changed keys, mute and descending scores. Oversized and corrupt records give a warning. Denied reads leave existing scores intact even when the player changes a setting. Denied writes still allow play, and unrelated keys survive. |
| Touch | [Packaged touch tests](../tools/check_touch.mjs) exercise both thumbs, sliding off a pad, cancellation, short and full launches, rotation, menu actions and nudges at 360 × 600 and 600 × 360. Gameplay pads are at least 44 × 44 CSS pixels and clear of the table. |
| Offline | Keyboard and touch runs each start with a fresh profile, block network access after loading, play three balls through six full launches, reach 78,000, restart and verify the score list. All observed game requests stay under `/pinball/`. |

The keyboard and touch checks each follow a short launch through a catch, release and shot. They sample the painted ball at the right pivot, partway down the lowered flipper and above both flippers after a fresh press. The previous build failed the catch check on both inputs.

A local physics sweep tried 1,001 launch strengths from 0 to 1 in steps of 0.001 with neither, left, right or both flippers held from launch. After 30 seconds of simulated time, 3,228 balls had drained and 776 had settled at a held pivot. All 776 drained within two seconds of release. With both flippers down, all 1,001 drained within eight seconds.

Additional high-density display checks exercised visible flipper motion, control bounds and page fit in Chromium. Desktop windows at 890 × 580, 1024 × 768 and 1366 × 768 and tablet layouts at 768 × 1024 and 1024 × 768 passed at 2× pixel density. Phones at 360 × 600 and 390 × 844 passed at 3× in both orientations.

For the final artwork check, launch with a short tap and hold the left flipper. Check that the ball stands out from its trail, that the gold skill-shot award remains legible over the red pocket and that the green rings surround both ramp labels. In the [desktop](table.webp) and [landscape](landscape.webp) captures the lettering clears both rails. The [portrait](phone.webp) capture shows the unlit table and launch controls.

The local machine denied loopback listeners. With `PINBALL_TEST_PIPE=1`, the test harness presents the actual package to Chromium at a synthetic `/pinball/` origin through the debugging pipe. Temporary profiles isolate storage. The standard CI path uses a real HTTP listener with the same resource and browser checks. Live HTTPS remains a separate check.

The local `Ion-Harbor-Pinball.zip` has SHA-256 `dd40a46813bbdac4f7271f567b752636e7c25ac29e3a583b6a7a8ee03bd8116c`. Every extracted site file matched the tested package. During development, an independent checkout passed package verification and produced different Wasm hashes. Verify each release artifact directly and publish the same files that passed the browser checks.

## Frame timing

`mise run test-timing` samples each layout for 60 seconds. The observer measures intervals between animation frames and reads the lower edge of each painted flipper in the moving canvas layer after an input. Each run alternates presses during play and launches again after drains.

| Emulated display | Intervals | Frame p95 | Longest interval | Inputs | First motion p95 | Maximum sampled frames |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Desktop 1280 × 720 | 3,599 | 16.7 ms | 33.3 ms | 170 keys | 33.8 ms | 2 |
| Touch 390 × 844 | 3,596 | 16.8 ms | 83.3 ms | 157 touches | 36.1 ms | 2 |

The measurements describe the headless rendering loop. The input clock starts when Chromium receives an event. Physical touch sampling, compositing and panel scanout require a device test. The 50 ms simulation catch-up limit bounds work after long stalls.

## Release checklist

Record the release commit, build URL, OS, browser version, hardware, orientation, refresh rate and pass or failure for each check.

- [ ] Confirm the public repository and pushed commit. Run the workflow on a pull request and the default branch. Verify the pull request cannot deploy.
- [ ] Review the [public identity and notices](provenance.md) including generated runtime data. Retain the approved artifact and its commit.
- [ ] On a 60 Hz desktop, check frame pacing, flipper response, real tab switching with both flippers or the plunger held, and explicit resume. Test a small window and resize during play.
- [ ] On a physical iPhone in current Safari, play an entire game with touch in both orientations. Check the minimum usable viewport, safe areas, dual hold and release, cancellation, app switching, rotation, menu navigation, sound, restart and the score list. Measure contact to visible flip against the two-frame goal.
- [ ] Repeat on a physical Android phone in current Chrome. Record the same observations and latency.
- [ ] Publish the browser build with GitHub Actions as the Pages source and `PINBALL_RELEASE_READY` set to `true`. Physical phone checks are not a publication gate for the browser build.
- [ ] Smoke the published HTTPS project path in current desktop Chrome, Firefox and Safari. Check first load and reload, asset URLs, a disconnected game, local records, and recovery from failed startup.

If a deployment regresses, disable publication while investigating and redeploy the known-good commit after verification. Preserve the existing local record key.
