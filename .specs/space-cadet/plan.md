# Space Cadet Pinball Implementation Plan

## Current implementation

See the [Ion Harbor gameplay improvement plan](../harbor-playfield/plan.md) for the follow-up work on table paths, lane control, awards and presentation.

The shipped design is **Ion Harbor Pinball**, an independent space pinball game built on the Rust table in this workspace. The historical brief and research below describe the project's starting point. Use the [current verification record](../../docs/verification.md) and [asset inventory](../../docs/provenance.md) for this build. The original art, motion, layout, sound and automatic save limit are specific to Ion Harbor. This project makes no compatibility or parity claim.

## Research

The [approved spec](spec.md) defines gameplay parity with ClassicReload's Windows 95 demo, original presentation, Rust + NSH, touch at launch, and GitHub Pages. This is greenfield. Cards already packages a Rust NSH app at a Pages project path; Rise proves a Rust simulation can drive an angled Canvas2D scene with browser verification, but its handwritten viewport and audio host are not reusable here. [NSH web](https://nsh.dev/docs/web), [Canvas](https://nsh.dev/docs/canvas), and [touch](https://nsh.dev/docs/touch-and-gestures) document the primitives, not their suitability for this game. Prove that on phones before expanding the table.

## Reuse

Use Cards' workspace and `mise` packaging pattern (`../cards/mise.toml`, `../cards/app/nsh.json`) and Rise's native/Wasm scenario tests and browser test gate (`../rise/mise.toml`, `../rise/.github/workflows/deploy.yml`). Reuse patterns, not transport crates, JavaScript, or assets. Use the NSH Rust UI for accessible menus and HUD; try NSH Canvas for the playfield before direct Canvas2D via Rust Web APIs.

## Invariants and security boundaries

`crates/pinball-core` owns table geometry, simulation time, physics, rules and ordered events. `app` maps raw inputs to actions and reads game state/events for presentation. Neither device input, draw cadence, audio nor storage decides rule outcomes. Use fixed simulation ticks, a stable contact/event order, and bounded frame catch-up; discard elapsed paused time. Test identical timed input at different frame rates. Scenario fixtures must expose tunneling, duplicate score/drain, and incorrect transition precedence. The app owns only namespaced local records; no telemetry or remote runtime dependencies. Ship only assets recorded in the provenance catalog, never original Windows resources.

## Quality gates

Establish `mise run rust` for `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --locked --target wasm32-unknown-unknown -p pinball-app`, and `cargo test --workspace --locked`. Use Clippy's three-argument threshold and function-size/dead-code warnings, and Rise's `cccc` precedent for newly written functions with cyclomatic complexity above five; use coherent domain types and transitions rather than dummy wrappers or broad suppressions. `mise run web` produces `dist/Pinball`; `mise run serve` mounts it at `/pinball/`; `mise run test-web` drives that packaged surface, including browser lifecycle and failure cases. Keep browser tooling out of the shipped artifact.

## Definition of done

All spec acceptance criteria pass. The reference checklist maps each feature and mission to test or playtest evidence. Real device evidence includes a full touch-only game on iPhone Safari and Android Chrome, both orientations, interrupted inputs and flipper timing. The checked artifact runs at the public HTTPS path and survives loss of connectivity after loading. Rights review and provenance cover the public title and every shipped asset.

## Assumptions

Use the playable ClassicReload demo and record its edition and observed behavior. Secure access to the physical phones for the release checks. Record the 60 Hz desktop and phones, and use a 640 x 480 usable desktop layout floor initially; mobile floors remain 360 x 600 and 600 x 360 CSS px. Use `Pinball` internally until public naming review. No release or parity claim if reference access or physical validation is missing.

The [ClassicReload playable reference](https://classicreload.com/play/win9x-3d-pinball-space-cadet.html) boots Windows 95. It is the authority for observed play; guides and other editions are secondary evidence only. Do not use it as a runtime dependency or asset source.

## Risks

- **NSH draw or touch latency:** measure a real two-flipper loop first. If NSH Canvas or its events miss targets, keep NSH menus and bind the canvas/input directly from Rust. If neither meets the spec, surface the blocker rather than adding handwritten JS or dropping mobile.
- **Playable but wrong:** calibrate characteristic shots against the demo and capture tricky event order in fixtures before multiplying mission content. Separate intended paths from collision surfaces where ramps cross.
- **Mobile viewport or browser interruption:** verify browser chrome, safe areas, backgrounding and rotation on hardware; emulator coverage is supplementary.
- **Rights and score compatibility:** keep expressive artwork distinct, require provenance before packaging, and preserve supported local record formats across release/rollback.

## Dependencies

Candidate NSH CLI/core/base: pin 0.10.1 together after slice 1 confirms packaging and hardware behavior ([upstream tag and Apache license](https://github.com/longbridge/nsh/tree/v0.10.1)). Use its compatible Rust toolchain, Wasm target and LLVM. Use `wasm-bindgen`/`web-sys` only for missing Rust-facing platform capabilities; [upstream](https://github.com/wasm-bindgen/wasm-bindgen) is MIT/Apache-2.0; match the CLI to the linked version. Prefer NSH storage if it can report failures and isolate keys. No physics engine, audio framework, or JS runtime dependency proposed. Review locked transitive and development licenses before acceptance; borrow the browser automation approach, not old version pins.

## Decisions

- One plain Rust core crate and one NSH app. Keep presentation in the app until a separate crate has a real consumer. No networking crate or workflow engine.
- Fixed perspective with explicit path levels and fast-ball collision coverage, not a general 3D simulator; start from reference geometry and compare feel rather than promising identical trajectories.
- Keyboard and touch are first-slice features; add responsive layout and event timing before detailed art. Use direct GitHub Actions check/build/deploy jobs; no persistent services or feature-flag infrastructure.

## Out of scope

Full Tilt variants, native apps, hotseat/online play, accounts, online leaderboards, gamepads, mid-game saves and offline cold starts. No original asset import, emulation, moving camera, or bug-for-bug parity.

## Slice 1: Launch and flip on desktop and phones

**Goal:** Open the local Pages-shaped package and launch and deflect a real ball with either keyboard or two thumbs. **Acceptance:** early subset of AC-002/004/006/008/009, including both orientations, cancellation, and responsiveness before adding content.

| Task | Do | Covers | Test / verify |
| --- | --- | --- | --- |
| 1.1 [3] | Bootstrap workspace, `app/nsh.json`, `mise.toml`, pinned toolchain, artifact and browser runner. | REQ-006; quality gates | `mise run rust`, `mise run web`, `mise run serve`; open `/pinball/`. |
| 1.2 [3] | Build a fixed-tick launcher, two moving flippers, wall and drain in `pinball-core`; draw the same geometry in the Rust app. | REQ-001; frame-rate and collision invariants | `cargo test -p pinball-core --test physics`; charge, deflect, drain, compare frame cadence. |
| 1.3 [5] | Wire keyboard and independent touch ownership, touch-safe phone layouts, pause, touch cancel and rotate behavior; test first-gesture sound with an original effect. | REQ-003/004/007/008 | `mise run test-web`; real two-thumb hold/release, canceled plunger, both orientations, sound unlock. |
| 1.4 [3] | Record frame/input timing, reference devices, demo edition, and short reference shot traces; select the Rust Canvas/input path based on results. | AC-006/008/009; toolchain decision | Repeat one-minute desktop capture and phone touch timing; retain measurements and viewport evidence. |

**Slice verification:** Local package, desktop and both reference phones. Table development may proceed while physical phone checks are deferred; those checks remain required before release.

**Desktop evidence (launcher slice):** NSH 0.10.1 package at `/pinball/`, headless Chromium 159 on Apple M1 Max, 1280 x 720 at a nominal 60 Hz browser cadence. Measured 3,601 `requestAnimationFrame` intervals over one minute with 13 launches: median and p95 both 16.7 ms. A canvas-pixel probe saw all 26 flipper presses within two animation callbacks (3.4-38.1 ms). This measures browser scheduling and canvas updates, not physical display presentation. Keep the NSH Canvas path for the prototype; physical iPhone Safari and Android Chrome timings and full demo reference traces are still unverified.

## Slice 2: Play and finish a scored game

**Goal:** Play on the full functional table, get a score, run out of balls, and restart. **Acceptance:** AC-002 table/skill shot, AC-003 normal ball settlement, AC-004 lifecycle, and AC-005 persistence.

| Task | Do | Covers | Test / verify |
| --- | --- | --- | --- |
| 2.1 [5] | Add bumper, sling, target, rollover and gate geometry; compare intended shots and high-speed contacts with the demo. | REQ-001 | Core `physics` scenarios for fast, glancing and held-flipper contacts; manual reachability. |
| 2.2 [5] | Add ramps with separate path levels, chute, black hole and wormholes; verify transitions and kickouts. | REQ-001/002 | Core `physics` scenarios for crossing, capture/release, and no duplicate sensor event. |
| 2.3 [5] | Implement reference launch awards, scoring, ball inventory, tilt and drain settlement; add rebind, score/ball HUD, and game-over controls. | REQ-002/003/004/007; once-only scoring and drains | `cargo test -p pinball-core --test scoring`; packaged playthrough including last ball, tilt, repeat, menu focus and restart. |
| 2.4 [3] | Store scores and preferences under a project namespace; surface failed reads/writes without stopping play. | REQ-005; local data boundary | `mise run test-web`; reload with valid, corrupt and blocked storage; unrelated key stays intact. |

**Slice verification:** Scoped core scenarios and packaged browser playthrough, plus a reference shot comparison.

## Slice 3: Progress from Cadet through Fleet Admiral

**Goal:** Select, start, finish or fail every normal Space Cadet mission; apply awards and rank progress. **Acceptance:** AC-003 and mission timers in AC-004. Add a row to the reference checklist alongside each implemented behavior.

| Task | Do | Covers | Test / verify |
| --- | --- | --- | --- |
| 3.1 [3] | Add mission selection/activation, fuel and expiry in the core and objective/progress in the HUD; implement Target Practice and remaining Cadet missions. | REQ-002/004 | `cargo test -p pinball-core --test missions`; eighth hit awards exactly once; cover ignored events and expiry. |
| 3.2 [5] | Implement Ensign through Lieutenant Commander missions and promotion transitions in the core. | REQ-002 | Core `missions` scenarios per mission with award, progress and reset assertions. |
| 3.3 [5] | Implement Commander through Fleet Admiral missions, Time Warp and terminal rank behavior; close checklist gaps. | REQ-002 | Core `missions` cases including upper-rank boundaries and promotion precedence. |
| 3.4 [5] | Finish field multipliers, bonus settlement, extra/replay balls, and competing mission/drain/tilt events; show relevant awards in HUD. | REQ-002/004; ordering and once-only invariants | Run core `missions` and `scoring` scenarios; compare simultaneous outcomes against the demo. |

**Slice verification:** Every checklist row has recorded reference evidence or a documented intentional difference, plus a passing scenario or named manual verification. Repeat native/Wasm input traces.

## Slice 4: Ship the public game

**Goal:** Complete a touch-only or keyboard game from the published URL, using no external resources. **Acceptance:** AC-001/005/006/007/008/009 and final feedback and presentation from REQ-004.

| Task | Do | Covers | Test / verify |
| --- | --- | --- | --- |
| 4.1 [5] | Finish original artwork, light cues, effects, shot help and menu presentation; document provenance and review public identity. | REQ-001/004/007/008; asset boundary | Physical phone and desktop playthroughs; mute/blocked audio, legible HUD, help and hit-target checks. |
| 4.2 [3] | Add `.github/workflows/deploy.yml` with PR checks and gated default-branch deployment of the exact checked artifact. Ensure startup failures surface and runtime URLs stay under `/pinball/`. | REQ-006, AC-001/007; no telemetry | `mise run test-browser` covers offline completion after load; check a PR run and public HTTPS smoke. |
| 4.3 [3] | Collect release evidence: complete games, minimum layouts, interruption recovery, timings, and source/license records. | AC-001 through AC-009 | Execute the final verification below and record results against the release commit. |

**Slice verification:** Preview the production artifact locally before publishing; smoke the deployed artifact on desktop Chrome, Firefox and Safari, iPhone Safari and Android Chrome.

### Release safety

PRs build/check without deploying. Publish the browser build after CI and asset-rights checks. Physical phone testing is not a browser publication gate. Limit Pages permissions to the deploy job; retain a known-good release commit and artifact. If a deployment regresses, redeploy the known-good artifact or revert and let the same checks republish; do not clear records. Check Actions status, startup errors, subpath resource statuses, and device smoke results after publishing. No app telemetry.

## Final verification

Run `mise run rust`, `mise run web`, and `mise run test-web` on the release candidate. Compare same-tick input traces across native/Wasm and varied presentation cadence. Record score and mission parity evidence, desktop one-minute frame pacing, phone press-to-flip timing, and full hardware playthroughs at both orientations. Confirm direct reload, no third-party game requests, a complete disconnected game after load, storage failures, and startup error handling. Publish the checked artifact, verify GitHub Actions and the live `/pinball/` path, and rerun the public smoke matrix.

### Earlier local verification record

- `mise run rust`: 45 integration tests and a ramp reflex unit test, plus format, Clippy, and Wasm compilation. All mission objectives are covered by rules traces; those traces do not prove the table's feel matches the demo.
- `mise run web` and `mise run test-web`: the packaged `/pinball/` entry and 13 referenced local resources served successfully. `actionlint` passed. The public [casonadams/pinball](https://github.com/casonadams/pinball) repository exists. The initial source commit is on `main`. GitHub Pages uses GitHub Actions as its source; see the release checklist for live verification.
- Chromium 159 headless on macOS: a complete offline game and restart after initial load, with only the preview origin observed. Blocking Wasm showed "This app could not be loaded" with a Reload action. At 1280 x 720, 3,570 frame intervals over 60 seconds gave a 16.8 ms p95. This is not a physical display or press-to-flip measurement.
- Chromium touch emulation: 360 x 600 and 600 x 360 fit without scrolling. Rotating with the plunger held paused without launching, and explicit resume worked. Headless WebKit timed out before the game surface could be verified; this does not establish a result for Safari on physical devices.
- Game art is drawn from original geometry and palette in `app/src/lib.rs`; game audio is synthesized from the Rust waveform in `app/src/sound.rs`. The app icon (`app/icon.png`) is an original geometric ball-and-flippers drawing. The app does not bundle original Microsoft or Maxis assets. NSH generates the runtime and its data; dependency/license and public identity review remain release gates.
- The packaged in-game guide opens by touch at 360 x 600 and with Tab and Enter on desktop Chromium. Closing the guide and returning to the table leaves the run paused.
- Native Rust versus Node Wasm: three 600-tick input traces matched at whole-coordinate precision. A fourth (green wormhole approach) had at most 0.00349 table units of positional drift, with no difference in score or live-ball state. This does not test differing browser presentation cadences.
- Scoring build: desktop Chromium completed a three-ball game and listed the final 95,500 in High Scores. Rule tests cover the Hyperspace post and outlane award expiry, the last-ball Replay boundary, launch-bumper upgrades, and Booster jackpot and bonus hold. The Chromium run is not a point-for-point comparison with ClassicReload.
- ClassicReload comparison: observed an ordinary 10,000-point Crash Bonus and a protected drain that re-deployed without advancing the ball number. Both outcomes were reproduced in the packaged desktop Chromium build with keyboard input.
- Local Firefox rendered the package, registered a keyboard skill shot, advanced to ball 2 with a 10,000-point crash bonus, and re-deployed a later quick drain without advancing the ball. Native Safari refused the session because Allow Remote Automation is off; no system settings were changed.
- `cadence.rs` covers the production fixed-step clock. For identical tick-indexed inputs, three frame patterns produce the same 480-tick score and Target Practice trace. A separate native/Node Wasm run matched across all three patterns. The packaged Chromium build still re-deploys a quick drain and awards the crash bonus on a later ordinary drain.
- Mission presentation: a keyboard launch in packaged Chromium selected Target Practice and showed the gold ring at the launch ramp. Rules tests verify that the Secret mission highlights only the next pocket and that Time Warp highlights both valid exits after the rebound requirement.
- `mise run test-browser` runs on a clean headless Chrome profile before the workflow uploads the Pages artifact. It verifies keyboard scoring, pause, offline completion and restart, reload restoring the high score and preferences but not the live run, and visible fallbacks for corrupt records, denied writes, and blocked Wasm. It also checks that game requests stay under `/pinball/`. The first local run exposed a root `/favicon.ico` request; configuring the original icon fixed the subpath leak.
- Desktop and touch plunger labels share one charge timer. The packaged desktop smoke test verifies that pausing mid-charge clears the meter, releasing while paused does not launch, and a fresh press works after resume.
- The desktop smoke test also emulates a browser blur/focus while Space is held. The run pauses, the charge clears, releasing Space does not launch, and returning focus does not resume the game. Browser automation did not produce a real OS-level tab visibility transition; that remains a manual check.
- Gravity Well: a native input replay hit Hyperspace five times, entered the active attraction field 61.85 table units from the pocket, collected 50,000, and kept the ball live on kickout. The single-collection and reset cases also pass in `bonuses.rs`. The force and shot feel still need direct comparison with the demo.
- Wormhole destinations: a real launch trace entered Red with Green selected, earned 7,500 without lighting Replay, and kicked out live at Green. Packaged Chromium showed the cyan ring and named Green in the HUD after the ball hit its destination target.
- Desktop audio smoke: the package is silent before input, starts sound after a keyboard launch, and shows "Sound unavailable" when Web Audio is absent. A launch still scores in the no-audio case.
- Bonus lane: a native gameplay run completed Target Practice, lit the lane, and rolled through it on the same ball to collect 10,000 points and refill fuel. Rules tests also verify that lit collection does not multiply or consume the drain bonus.
- Reflex shots: native traces verified a quick ramp return for 25,000 and a Hyperspace jackpot plus reflex for 45,000. Desktop Chromium showed both green rings and their HUD label after a skill shot. ClassicReload sampling did not isolate a reflex award or expiry; the five-second window remains source-backed, not directly measured.
- Fuel rollovers: all six thresholds and scoring are covered by `scoring.rs`; `ranked.rs` uses a partial refill for the Maelstrom objective. Native input probes observed 500-point live crossings for Full, FiveSixths, TwoThirds and OneThird. Half and OneSixth still need live input traces. The latest package passed `mise run test-browser`.

### Current handoff

- All six fuel switch positions have real input traces. The core tests also exercise a late flip on each side, a held cradle, a stuck ball, ramp reflex boundaries, automatic saves and the handoff from expired mission to refueling.
- The build uses an original Rust-rendered cabinet and a responsive HUD. The packaged desktop and touch checks each play a three-ball game without network access, restart and find the saved score. The native and Wasm checks compare exact tick-by-tick results and positions at three frame cadences.
- Use the [release checklist](../../docs/verification.md) for device, repository and HTTPS checks. Keep physical phone checks separate from browser publication, and retain the attribution notices with the published artifact. Historical comparison work remains outside the Ion Harbor release claim.
