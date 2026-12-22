# Space Cadet Pinball Spec

## Status

Approved

## Problem

Recreate the experience of playing the Windows 95 Space Cadet table in a browser, using the ClassicReload demo as the playable reference. A player should recognize the shots, timing, scoring, and mission progression without installing Windows software, hunting for game files, or connecting to a game server.

## Users and stakeholders

- Returning players who expect the familiar table, controls, and rules.
- New players who need to learn how to launch, make shots, and start missions from within the game.
- Phone and tablet players who need to play comfortably with touch alone.
- Maintainers who need to verify the rules independently of the browser and publish a reproducible static build.

## Goals

- Deliver one complete, single-player table whose normal play follows ClassicReload's Windows 95 Space Cadet, from the first launch through Fleet Admiral and game over.
- Keep the original fixed-angle arcade feel, with independently created presentation and responsive controls.
- Make the complete game easy to play by touch on mobile browsers, with portrait as the default layout priority and landscape fully playable.
- Run the game and UI in Rust with Native Shell (`nsh.dev`), playable directly from GitHub Pages with no external runtime service or asset pack.

## Non-goals

- Full Tilt! Pinball variants or other tables, Windows emulation, a movable camera, or pixel-for-pixel and bug-for-bug compatibility.
- Multiplayer (including hotseat), public leaderboards, accounts, cloud saves, mid-game resume after reload, or native desktop packages.
- Gamepad play and offline cold starts are not required. Once loaded, a game must finish without a network connection.
- Bundling or importing the original executable, data files, art, fonts, sound, music, or logos.

## Current behavior

Pinball has no existing game or deployment. The neighboring projects validate different parts of the proposed approach:

| Reference | Observed pattern | Use for Pinball |
| --- | --- | --- |
| Cards | Pure Rust rules, Rust NSH UI, and a static web package at `/cards/` with no custom web host | Follow its small Rust app and project-path publishing model. Do not bring over iroh, relay discovery, or the networking crate. |
| Rise | Deterministic Rust simulation, an angled Canvas2D scene, native and browser tests, and a static package at `/rise/`; its custom JS host wires up the viewport, controls, and audio | Follow its separation of simulation from presentation and its browser verification. Do not copy the handwritten host: NSH's Rust canvas and browser APIs called from Rust are the intended path. |

## Desired behavior

Opening the site shows a complete fixed-angle table, a clearly labeled score and ball display, and a way to start or read the controls. The player holds and releases the plunger, uses two independent flippers, and can nudge at the risk of tilting. Shots drive lights, score changes, and mission instructions. The player selects and starts missions with table shots, completes objectives to earn awards and rank progress, and plays until there are no balls left. The final score can enter a browser-local high-score list, and a new game can start without reloading the page.

On a phone, the table and its essential status fit on one screen. The player holds the phone with both hands and works the left and right flippers with separate thumbs, without covering the ball. The touch controls and a short in-game guide explain how to launch, nudge, and pause; no physical keyboard or device motion is needed.

## Requirements

- **REQ-001: Playable table.** Recreate the reference table's functional shot layout: plunger and skill-shot lane, flippers, slingshots and bumpers, rollover lanes and target banks, launch ramp, hyperspace chute, black hole, wormholes, gates, and drains. Intended shots must be reachable with the flippers. The ball must stay visible and follow the rendered paths, including where ramps cross other paths at different heights. The playfield scales without stretching or hiding a playable area.
- **REQ-002: Space Cadet rules.** Use [ClassicReload's Windows 95 demo](https://classicreload.com/play/win9x-3d-pinball-space-cadet.html) as the playable reference for ball count, ball loss, skill shots, scores, bonuses, multipliers, extra/replay balls, tilt, missions, fuel, awards, and rank progression from Cadet through Fleet Admiral. Record triggers, awards, resets, and intentional deviations. Cite guides and the XP community port as secondary sources where a demo trace is not yet available; observations from the demo take precedence.
  - **Ramp spinner.** Either flipper can send the ball up the center ramp. A scoring crest crossing fills the tank exactly once, before the return gate and regardless of which exit the player chooses. A rollback or a tilted shot earns no refill. The same hit can accept a selected mission or advance one stage, including the refuel objective. It gives no extra flag spins or points and cannot revive an expired mission. This is an Ion Harbor rule.
  - **Fuel rollovers.** Six optional switches top up to one-sixth, one-third, one-half, two-thirds, five-sixths, or full. They never subtract fuel. Each crossing awards 500 base points and can satisfy a refuel objective even when the tank already exceeds the threshold.
  - **Reflex shots:** The first scored skill-shot exit on each ball fills the tank and opens both five-second reflex windows. Ramp release reopens the ramp window; a Hyperspace entry reopens its own. An eligible ramp shot replaces ordinary ramp points with 25,000 unless it accepts a mission. An eligible Hyperspace shot adds 25,000 to the normal award. Neither reflex bonus is multiplied. Indicate availability without hiding mission guidance. See the [rules reference](rules-reference.md) for evidence and timing differences.
- **REQ-003: Controls and lifecycle.** Default to the original gameplay keys: `Z` and `/` for flippers, `Space` to charge/release the plunger, and `X`, `.`, and `Up` for nudges. Allow rebinding. Both flippers can be held independently and together; holding a nudge key must not generate new nudges from keyboard repeat. The keyboard can reach all menus with a visible focus indicator. In active play only, bound keys must not also scroll or activate UI controls. Pause on focus loss or hidden tab, clear held inputs, and require explicit resume. Paused play advances neither the ball nor mission timers.
- **REQ-004: Readable presentation.** Show score, ball, rank, mission objective and progress, and relevant tilt or bonus messages. Convey essential state with text or distinct shapes as well as color. Provide in-game controls and shot help, plus original or cleared sound effects for launch, impact, mission completion, tilt, and drain. First sound follows a player gesture and browser policy; sound can be muted, and no rule depends on audio.
  - **Refill guidance.** Keep the countdown visible. At low fuel, guide both catches to the center ramp and show the spinner and refill there. Keep optional top-ups quiet. A player with reduced motion or muted sound can still recognize the award.
- **REQ-005: Local records.** Persist completed high scores, sound preferences, and key bindings in the current browser profile. List scores highest first. A new game resets only the current run. If storage is unreadable or unavailable, the table remains playable, with clear notice when records or preferences cannot be saved.
- **REQ-006: Static delivery.** GitHub Actions must build and check the Rust app before publishing an NSH static package to the GitHub Pages project path (`/pinball/` at the default project URL). The site, Wasm, and all shipped assets load from that path on a clean visit or reload. No login, backend, relay, third-party runtime fetch, cross-origin isolation headers, or manual asset import is required. If startup fails, the page shows an actionable error instead of an indefinite loading indicator.
- **REQ-007: Mobile controls.** Provide separate, labeled left and right flipper pads within reach of the corresponding thumbs. A flipper engages on contact, stays held, and releases independently; two fingers can hold both at once. Provide a hold-to-charge, release-to-launch control with visible charge, and distinct left, right, and bottom nudge controls that fire once per deliberate touch. Start, pause, resume, help, mute, scores, and restart must work by touch. Gameplay touches must not scroll or zoom the page. Canceled touches clear the affected input without launching the ball or nudging. Rotating the phone pauses play and clears held inputs; the current game resumes only when the player chooses Resume.
- **REQ-008: Mobile layout.** In portrait and landscape, keep the complete playfield, ball, essential HUD, and gameplay controls visible together without scrolling, zooming, or entering fullscreen. Keep touch controls clear of the playfield, cutouts, and system gesture areas. Touch targets for gameplay and menus must have at least a 44 x 44 CSS-pixel non-overlapping hit area. Help and scores may scroll when they are open.

## Invariants and security boundaries

- Physics and rules run in Rust without depending on the renderer, DOM, audio, storage, or network. Given the same initial state and simulation-time inputs, neither the input device nor the presentation rate can change scoring, event order, or ball count.
- One scoring event is applied once; a scored drain is settled once. A visible collision cannot pass through a solid wall or flipper at supported ball speeds. An intended gate, ramp transition, or capture/release is not a collision failure.
- Scores and key bindings are local and untrusted. Missing, malformed, or unavailable storage must not stop play, and clearing Pinball data must not clear unrelated data on the same origin. No telemetry or player data is sent by the app.
- Only original assets or assets with documented redistribution rights may enter either the repository or the Pages artifact. Use a distinct public title and visual identity and do not imply Microsoft affiliation. The original is a behavioral reference, not an asset source. The community port's source license does not grant rights to Windows game resources.

## Definition of done

- A reference checklist covers every in-scope shot, scoring feature, mission, and rank. Each rule has a recorded source or demo observation, expected result, and a passing automated scenario or a named manual verification for play feel.
- Native Rust checks pass. Browser checks exercise the actual packaged site under `/pinball/`, including focus loss, input, persistence, and blocked audio/storage. A playtest compares shot reachability and flipper feel against the ClassicReload demo and records differences.
- The deployed HTTPS site is smoke-tested in current desktop Chrome, Firefox, and Safari. On a physical iPhone with Safari and a physical Android phone with Chrome, a player completes a game by touch alone and verifies both orientations and interruption recovery. Record the devices, browser versions, viewport sizes, and observed input response. A clean browser profile can play a complete game without fetching anything outside the site. Published art and audio have provenance and license records. The release name and presentation have been reviewed for rights and confusion risk.

## Acceptance criteria

- **AC-001:** Given a fresh visit to the deployed `/pinball/` URL, starting a game loads no third-party runtime resources and needs no files from the player. After loading, disconnecting the network still allows a complete game, recording a local score, and starting another game.
- **AC-002:** Given a ball in the launcher, holding and releasing the plunger with different charges produces different trajectories; a qualifying launch earns the reference skill-shot award once. Either flipper, or both together, can deflect the ball. Recorded high-speed ramp, bumper, and flipper scenarios show no pass-through or unintended path changes.
  - From either settled catch a blue-mark shot and its adjacent timings fill the tank at the crest without a second button. A short shot can still roll back. Track the timing and route to each target, including contacts that require a gate, a rebound, or a lit feature. Verify mission routes with actual flipper inputs.
- **AC-003:** Given Target Practice is active, the first seven qualifying bumper hits do not complete it; the eighth awards 500,000 mission points once, in addition to any normal hit score. A promotion scenario and late-rank scenarios agree with the reference checklist. Mission timeout, extra/replay ball, drain, and tilt scenarios agree with the checklist for score and next state.
- **AC-004:** Given both flippers or the plunger are held, switching tabs pauses play, clears those inputs, and neither launches the ball nor spends mission time. Returning does not resume automatically; the next deliberate press works normally. During play, key repeat does not multiply one nudge into a tilt.
- **AC-005:** Given a completed game, a changed key binding, and muted sound, reloading under the same origin restores the score, binding, and mute setting but not the unfinished run. With storage blocked or corrupted, play still works and any failure to save is visible. With audio blocked, essential feedback remains visible.
- **AC-006:** Given the reference 60 Hz desktop setup, during an active one-minute session at 1280 x 720, the 95th percentile frame interval is at most 20 ms and visible flipper response occurs within two displayed frames of a press. Record the setup, browser, and result. A smaller window and a resize during play keep all lanes, drains, flippers, and core HUD values visible without changing the simulation.
- **AC-007:** Given a pull request, CI verifies Rust and the packaged site without deploying it. Given a passing default-branch build, Pages publishes the checked artifact. The uploaded artifact contains no unapproved assets; all game resources resolve under `/pinball/` on a direct visit.
- **AC-008:** Given a fresh visit on either reference phone, the player can start, charge and launch at different strengths, use all three nudges, pause, open help, mute, finish a game, read the local score list, and restart without a keyboard or device motion. Holding both flippers and releasing either leaves the other raised. Ordinary gameplay touches do not move or zoom the page; on the reference 60 Hz phones, visible flipper response occurs within two displayed frames of contact.
- **AC-009:** At usable viewports of 360 x 600 and 600 x 360 CSS pixels, the full table, essential HUD, and gameplay controls fit without overlap or scrolling, and required targets meet the minimum size. With a flipper or plunger held, rotating the phone or switching apps pauses the run and clears the input without an accidental shot, nudge, or loss of mission time. After explicit resume, the next new touch works normally. If the browser cancels a touch without pausing, that control releases without triggering another action.

## Edge cases

- Fast or glancing flipper, rail, and bumper contacts; a slow ball resting on a raised flipper; a ramp crossing above a lower lane; a sensor crossed repeatedly; a ball stuck in geometry.
- Tilt and drain on the same update; last-ball drain with an extra/replay award pending; mission objective completed as its timer or fuel expires. Match the demo's ordering where observable and document unresolved cases rather than silently picking an order.
- Alt-tab or blur during a held key, remapping conflicts, key repeats, blocked first sound, and focus in a menu while a gameplay key is pressed.
- One thumb lifts while the other stays down, a finger slides off a pad, the browser cancels a touch, or the phone rotates or backgrounds mid-charge. Browser bars and safe-area insets can reduce the playable viewport.
- Resize, different refresh rates, browser throttling, storage quota or denial, corrupt records, and failed asset or Wasm loading.

## Constraints

- All application code, including UI, renderer, controls, and audio orchestration, is written in Rust. NSH's generated web runtime and generated Wasm bindings are allowed; handwritten JS/TS or a separate web frontend are not. Static HTML/CSS produced by the packaging tool are delivery assets, not a second UI stack.
- Use a fixed-perspective, 3D-looking playfield (2.5D); a full 3D renderer is not required. Collision geometry must support stacked paths where the original table does, regardless of drawing technology.
- Use a version-pinned Rust/NSH toolchain and a deployable artifact that works under the project URL, not just at localhost root. No runtime dependency on other projects hosted under the same domain.
- Mobile release targets are current Safari on iOS and Chrome on Android. The minimum usable gameplay viewport is 360 x 600 CSS pixels in portrait or 600 x 360 in landscape, measured inside browser chrome and safe-area insets.

## Risks and mitigations

- **The rules match but the shots feel wrong.** Compare launches, aimed shots, catches, ramp exits, and drains against the demo, not just against scores. Use manual comparison alongside repeatable collision and rule scenarios.
- **The browser stack introduces latency or misses controls.** Demonstrate simultaneous keys, two-thumb input on iOS and Android, touch cancellation, resize, active-play frame pacing, and audio activation in the packaged Rust NSH page before committing to a rendering path. Rise's custom host is evidence of the boundary, not permission to relax the all-Rust constraint.
- **Reference notes disagree across releases.** Verify disputed scoring and edge cases against the ClassicReload demo and record observed behavior and intentional differences. Other editions are secondary evidence, not substitutes for a demo observation.
- **A convincing look could be confused with the original release.** Preserve shot behavior and fixed-perspective legibility with distinct art, audio, and branding; review provenance and identity before public deployment.

## Open questions

- Non-blocking: choose the public title and confirm the reference desktop and 60 Hz phones, smallest desktop viewport, and pinned NSH version during planning. The XP reference build should be recorded with the checklist.

## References

- Cards: `../cards/README.md`, `../cards/app/nsh.json`, `../cards/mise.toml`, `../cards/.github/workflows/deploy.yml`.
- Rise: `../rise/README.md`, `../rise/app/nsh.json`, `../rise/app/host.js`, `../rise/mise.toml`, `../rise/.github/workflows/deploy.yml`.
- Native Shell: [Rust apps](https://nsh.dev/docs/rust), [Canvas](https://nsh.dev/docs/canvas), [Web packaging and browser APIs](https://nsh.dev/docs/web#browser-apis-from-rust), [touch and gestures](https://nsh.dev/docs/touch-and-gestures).
- Mobile: [W3C guidance on touch target size](https://www.w3.org/WAI/WCAG22/Understanding/target-size-enhanced.html), [browser touch cancellation](https://developer.mozilla.org/en-US/docs/Web/API/Element/pointercancel_event).
- GitHub: [Pages hosting and project paths](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages), [Pages deployment workflows](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages).
- Game references: [Microsoft's Windows history](https://devblogs.microsoft.com/oldnewthing/20121218-00/?p=5803/), [StrategyWiki gameplay](https://strategywiki.org/wiki/3D_Pinball_for_Windows:_Space_Cadet/Gameplay), [controls](https://strategywiki.org/wiki/3D_Pinball_for_Windows:_Space_Cadet/Controls), [Cadet missions](https://strategywiki.org/wiki/3D_Pinball_for_Windows:_Space_Cadet/Cadet).
- Rights and storage: [U.S. Copyright Office on games](https://www.copyright.gov/register/tx-games.html), [community port's resource requirements](https://github.com/k4zmu2a/SpaceCadetPinball#how-to-play), [browser storage scope](https://developer.mozilla.org/en-US/docs/Web/API/Window/localStorage).
