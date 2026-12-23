# Ion Harbor · First ball and progression

## Research

This follows the [original requirements](../space-cadet/spec.md) and the gameplay review of 553ab41. Across 9,361 deterministic openings with varied flips, all 1,633 ordinary Cadet accepts drained within 330 ticks. One left nudge at ramp exit produced 456 cases of progress. The first skill award was unreachable and an 831 ms launch repeatedly scored while stuck. The test that started Target Practice ended at acceptance. The player needs to be able to finish it.

## Reuse

Keep the fixed-step Rust table, shot decks, capsule collisions, independent flipper strokes, mission catalog and timed bonus banks. Use the existing NSH paint layers and generated audio, browser actions, disposable profiles and native/Wasm trace harness.

## Invariants and security boundaries

All shots and awards belong to pinball-core. Rendering, timing input, local storage and sound remain app concerns. Preserve reproducible physics, local-only data, the original art direction, desktop keys, touch targets and no-input ball loss. A still flipper can catch and roll. Only its upstroke can power a shot.

## Quality gates

Run `mise run rust`, `mise run test-traces`, `mise run web`, `mise run test-web`, `mise run test-browser`, `mise run test-missions`, `mise run test-timing`, `mise run zip` and the ripwire-rs test gate. Keep short helpers and at most three arguments, with no broad lint exceptions. Check observable shots at 120 Hz and real packaged UI at desktop and both phone orientations.

## Definition of done

Demonstrate all three ordinary starter missions from real launches and flips without nudges, including the resulting rewards. Prove a catch and a miss, both outlanes, a lit bonus, six skill levels, bounded recovery and steerable lane progress. Show the next meaningful shot and promotion progress. A player with audio blocked gets the same information.

## Assumptions

Keep the single original table and 17 missions. Retain documented mission and skill values. Balance the launch window, the payout on repeat saves and the difficulty of making further shots. Preserve the gameplay keys and use the playfield for touch nudges.

## Risks

Recalibrate brittle timing traces against actual collisions after geometry changes. Compare launch sweeps and exercise held catches for longer than automatic recovery. Check that new artwork never obscures the ball or phone controls. Profile the moving layer separately from the static playfield.

## Dependencies

Use the existing Rust, NSH and verification toolchain. No new runtime dependencies or assets.

## Decisions

Use a predictable catchable ramp and a second route through the upper field. Let a rising button edge move a lane bank, with a separate indication of mission objectives. Show awards where the ball is moving. Keep help available while a smaller control reference makes room for live status.

## Out of scope

New tables, multiplayer, imported game resources, a new renderer, remote services and automated publishing changes.

## 1. Reach the next shot

**Goal** — Turn the ramp into a controlled return. Give the player a choice between a catch and a harder upper play.

**Acceptance** — AC-002 and AC-003. Both side lanes work, the plunger lane is solid, the ball stays playable and all six skill awards can be earned.

#### Task 1.1 · Build real returns and gates [5]

**Do** — Align the decks, outlanes, rails, sling gaps and sensors in core shots, fixtures and physics. Handle recurring stalls without disturbing catches.
**Covers** — REQ-001, fixed-step invariants.
**Tests and verification** — Replay caught, missed and redirected returns with `cargo test -p pinball-core --test physics` and the shot suite.

#### Task 1.2 · Tune charge and scoring [3]

**Do** — Spread the plunger awards in the core and prevent a saved relaunch from farming the same award.
**Covers** — REQ-002.
**Tests and verification** — Check award timing, launch traces and a full game with `cargo test -p pinball-core --test scoring`.

#### Task 1.3 · Play the starter missions [5]

**Do** — Tune follow-up shots using real inputs and document the deliberate routes in mission tests.
**Covers** — AC-002, AC-003.
**Tests and verification** — `cargo test -p pinball-core --test missions`, native/Wasm comparison and repeated scripted openings.

## 2. Control the upper field

**Goal** — Use flippers to line up lane lights and see the next reward.

**Acceptance** — A press rotates progress once. Holding, pausing and tilting cannot grant awards. Mission counters remain independent.

#### Task 2.1 · Make lane lights steerable [3]

**Do** — Extend core flipper actions, bumper banks, status and rule tests.
**Covers** — REQ-002 and REQ-003.
**Tests and verification** — Prove wraparound, direction, an upgrade, decay and resets in `cargo test -p pinball-core --test bonuses`.

#### Task 2.2 · Expose earned and upcoming awards [3]

**Do** — Derive lane, kickback, jackpot, Hyperspace and promotion feedback from existing core state.
**Covers** — REQ-002, REQ-004.
**Tests and verification** — Verify the award ladder and its expiry through public status with `cargo test -p pinball-core`.

#### Task 2.3 · Aim the opening and the Orbit gate [3]

**Do** — At full power, let a single held flipper shorten the plunger stroke for a repeatable opening. Show the intended target while charging. On the way up Orbit, allow the left flipper to open a gate above the multiplier bank.

**Covers** — REQ-001 to REQ-004, AC-002.

**Tests and verification** — Confirm both physical Orbit returns and replay all three full-charge openings with keyboard and touch.

#### Task 2.4 · Link three distinct shots [3]

**Do** — Link the Orbit, Launch ramp and Hyperspace tracks in any order. Allow six seconds between different shots and pay a flat 100,000 on the third.

**Covers** — REQ-002 and AC-003.

**Tests and verification** — Check expiry, repeats, tilt, drain, multiplier and a complete three-route run using only flipper presses.

#### Task 2.5 · Continue on the same ball [3]

**Do** — Open a right-controlled gate during Hyperspace. Feed the full fuel rollover, slingshot and bonus lane. Leave the ordinary left return available.

**Covers** — REQ-001, REQ-002 and AC-003.

**Tests and verification** — Make three awards and start Bug Hunt on ball one. Verify both gate choices, multiplier progress and opposing catches through the package.

#### Task 2.6 · Make late-rank shots practical [5]

**Do** — Give the launch ramp a controllable exit above the hazard and selector banks. Preserve a normal return when a flipper was already raised through entry. Mark lowered targets as open paths and guide follow-up shots through them.

**Covers** — REQ-001, REQ-002, REQ-004 and AC-003.

**Tests and verification** — Demonstrate both bank shots from three blue-mark timings. Release either flipper before the gate and verify the resulting contacts and catch. Finish Science after Target Practice. Compare all the catches of a one-ball climb to Fleet Admiral, including Maelstrom, between native Rust and Wasm. Branch from earned ranks and verify every remaining mission with launches, flips and nudges.

## 3. Read and hear the table

**Goal** — Make current priorities legible without leaving the playfield.

**Acceptance** — Rank progress and earned lamps persist, dual goals are distinct, guidance and bonus sounds work on the packaged game, and the controls remain usable at phone size.

#### Task 3.1 · Paint the new playfield and feedback [5]

**Do** — Use shared geometry in app art. Render moving lane lights, return rails, progress, objectives, kickbacks and reward sequences in the appropriate canvas layers.
**Covers** — REQ-001 and REQ-004.
**Tests and verification** — Inspect screenshots and play through a mission after `mise run web`.

#### Task 3.2 · Update the HUD, help and audio [5]

**Do** — Adapt the app HUD, menus and synthesized sound to guide the next choice on each layout.
**Covers** — REQ-003 through REQ-005, REQ-007 and REQ-008.
**Tests and verification** — Check audio, mute, local records, keyboard, multitouch and interruptions with `mise run test-browser`.

#### Task 3.3 · Release both thumbs cleanly [3]

**Do** — Track which fingers and keys hold each control. Route releases by identity through a stable parent, recover missed releases and keep the button fill synchronized with the arm.

**Covers** — REQ-003, REQ-007 and AC-009.

**Tests and verification** — Check both lift orders, rapid replacement, interrupted events, mixed touch and keyboard, both orientations and release during a live ball. Recovering a missed launch release must cancel the pull.

#### Task 3.4 · Tap the playfield to nudge

**Do** — Remove the three nudge buttons. Map the left, middle and right thirds of the drawn table to the existing left, up and right actions. Keep the flippers independent and show the direction of an accepted tap on the rail.

**Covers** — REQ-003, REQ-004, REQ-007 and AC-009.

**Tests and verification** — Check the ball's path for each direction. In portrait and landscape, hold both flippers and tap with a third finger. Check tilt, drag, cancellation, blank margins and a finger held through pause and resume.

#### Task 3.5 · Launch and hear the first ball on mobile

**Do** — Let the player hold the pad or the ball in the launch lane. Show the charge on both rails. Accept touch when the browser fails to deliver a pointer press. Start audio on a player gesture and let the next interaction wake suspended sound.

**Covers** — REQ-003, REQ-004, REQ-007 and AC-002.

**Tests and verification** — On the packaged page, check taps, holds, lost capture, cancellation, two-thumb aiming, the moving ball, mute and the unmute chime. Record physical Brave, Safari and Chrome observations separately.

#### Task 3.6 · Give the ball more room around the tracks

**Do** — Widen the field around the existing flippers. Give Orbit an outside bank and move the ramp return past the shooter. Let a glancing ball reach the target banks. Keep each track reachable at its painted mark.

**Covers** — REQ-001, REQ-004 and REQ-008.

**Tests and verification** — Compare shot rates, repeat entries, mission progress and time on rails with `e5059fc` using the same inputs. Replay all 17 missions. Check the cabinet, controls and nudge boundaries at the smallest supported sizes.

#### Task 3.7 · Leave room for long shots past the numbered pockets

**Do** — Move the pockets off the main firing lines. Give each one an approach from a flipper and allow a rim pass. Carry speed up the raised rails, score at the crest and return short shots to the player. Show the actual paths in the guide. Keep input timing consistent between display frames.

**Covers** — REQ-001, REQ-003, REQ-004 and REQ-008.

**Tests and verification** — Compare the same openings against `ac5ba66`. Measure pocket and ramp rates, uninterrupted shot height, upper-field access and mission progress. Check the catch on a rollback, a near-stall at the Orbit gate and the twelve guide examples. Verify the same controls and mission awards in the packaged game. Check Apple audio session selection, interrupted output, fallback playback, mute and retry separately from listening on a phone.

#### Task 3.8 · Keep the next shot in view and the mission in play

**Do** — Keep the goal and count below the flippers. Show a path and timing ring from a settled catch. Keep the ring during the roll and the shot instructions above the portrait controls. Use a copy of the table for the preview. Carry a selection or active mission into the next ball with the same stage, distinct hits, dropped plates and any required timed setup.

**Covers** — REQ-002, REQ-004, REQ-007 and REQ-008.

**Tests and verification** — Check a selection on relaunch, the eighth hit after a drain, the nine Science targets, the lane banks and the three timed setups. Play through a drain and award on the packaged page with keys and touch. Check the two different paths, the ring during the roll, the progress bar and the table position when the score grows.

#### Task 3.9 · Share the returns between flippers

**Do** — Keep the open lower field and the flipper geometry. Let a skill launch and the left plunger stop set up a left catch. Allow the approach to the blue ramp and the player's choice at the gate to change the receiving side. Show the player where to catch without steering a free ball.

**Covers** — REQ-001, REQ-003, REQ-004 and REQ-008.

**Tests and verification** — Compare first approaches, returns by route, repeated presses and long runs on one side with `7ba2855`. Check a straight approach, a released angled shot and a held right return. Play left to right and back on the packaged page. Repeat the mission, rollback and bank shot checks.

### Aim and fuel review

**Research** — In 0ea0136 a plain ramp could miss all six switches. The first catch sweep also found the far upper lane missing without a nudge. [Attack from Mars](https://pinball.org/rules/attackfrommars2.html) separates the ramp entrance from the switch confirming a completed climb. In [Foo Fighters](https://pinside.com/pinball/machine/foo-fighters-le/details), one New York mode spinner action adds time. The [Mission Pinball Framework layout guide](https://missionpinball.org/latest/physical_building/layout_considerations/) recommends checking unobstructed ball-width paths and controllable returns.

**Decision** — Give one full tank for the existing crest event. Keep ordinary scoring, optional rollover contacts and the clock. Reuse the physical shot paths and existing motion and HUD layers. Favor measured changes to failing shots and their approaches. Keep the open lower field, free-ball physics and existing input scheme. Recheck accessibility of both the shot and its return after each change.

#### Task 3.10 · Measure deliberate shots [3]

**Goal** — Separate first contacts, bank shots and gated feeds from encounters later in a rally. Identify fragile or missing shots.

**Acceptance** — REQ-001 and AC-002. Use the public table API to sweep both catches. Account for every bank plate, bumper, sling, sensor and shot. Record the inputs and compare against 0ea0136.

#### Task 3.11 · Refill on a made ramp [3]

**Goal** — Award fuel in the core and show the turn of a dedicated spinner on the raised ramp. Guide low fuel to one shot from either hand and remove the competing switch label and pulse.

**Acceptance** — REQ-002 and REQ-004. Exercise both catches, all returns, rollbacks, tilt, an empty tank, acceptance and consecutive mission stages. Inspect the HUD and award at phone and desktop sizes with motion enabled and reduced.

#### Task 3.12 · Make difficult objectives deliberate [5]

**Goal** — Improve routes to the weak targets identified by the sweep. Show the player the approach and any gate choice.

**Acceptance** — REQ-001, REQ-004 and AC-002. Compare reachable windows, fuel starvation, shot mix and hand balance with the same control inputs. Verify all 17 missions, including difficult lane and bank objectives, and exercise the shot map in the package.

### Launch and upper-right review

#### Task 3.13 · Follow the shooter rail [5]

**Goal** — Keep the wide lower field. Carry a full plunge around the visible upper arch. Return short pulls through the lower flap. Give each pop bumper time to reset.

**Acceptance** — REQ-001 and AC-002. Check velocity changes at the entrance and exit, independent bumper contacts, all three full-charge selections, all six skill catches and clearance through the bend. Sweep the full pull range and compare native and Wasm replays.

#### Task 3.14 · Open the upper right [5]

**Goal** — Provide a clear line from each flipper to the red bank, retain the pink shots and make the fuel strip register a crossing in either direction.

**Acceptance** — REQ-001, REQ-002 and REQ-004. Exclude the plunge and forced returns from upper-right shot counts. Compare the same start conditions with `139af38`. Verify bank shots, catches, fuel, mission routes and the shot map in the packaged game. Record timing limits in the [target guide](../../docs/target-audit.md).

#### Task 3.15 · Clear slow returns [2]

**Goal** — Keep the medal and multiplier faces on their inclines and close the gaps where a slow ball can balance between two plates.

**Acceptance** — REQ-001 and AC-002. Replay the four affected pulls and the multiplier rally. Check that each ball rolls free and can be caught. Count automatic lifts in the first-ball comparison and confirm that all 59 contacts remain reachable.

#### Task 3.16 · Align the inlanes and flippers

**Goal** — Give the ball a continuous rolling surface from the inlane to the lowered flipper. Keep the open field, center gap and raised catches. Draw each guide, slingshot and flipper at the contact surface.

**Acceptance** — Exercise both inlanes from real ramp returns. Check speed across the pivot, moving shots, stable catches and the unassisted drain. Verify shot timings, corner access, all 59 contacts and the mission routes again. Compare left and right usage with the previous layout.

#### Task 3.17 · Identify the build and simplify the score

**Goal** — Show one zero at the start and group thousands as points accrue. Give players a short build ID they can report on desktop and mobile.

**Acceptance** — Check the score on a fresh game, on a scoring catch and after a restart. Check the desktop controls and the compact Guide for the build ID. Keep the playfield and controls stationary as the score changes.

## 4. Playtest and package

**Goal** — Verify the release players can open.

**Acceptance** — AC-001 through AC-009 for automated and local checks. Separate physical hardware and public deployment checks are recorded with their actual status.

#### Task 4.1 · Exercise the package and update player guidance [3]

**Do** — Update browser scenarios, README, rule notes, artwork captures and verification record. Build the static archive.
**Covers** — REQ-006, AC-001 and AC-004 through AC-009.
**Tests and verification** — Run all quality gates, compare the final simulation with baseline, and inspect both phone orientations and desktop.

## Release safety

Keep the previous package available for comparison. Publish only the same tested static package through the existing Pages process. The prior release remains the rollback option. Check load, input, score persistence and visible shot outcomes after deployment.

## Final verification

Record gameplay, browser, frame timing and package results in [verification](../../docs/verification.md), including any physical device checks still needed.
