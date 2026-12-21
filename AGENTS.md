# Repository instructions

## Design

- Keep one reason to change per module: table mechanics and rules belong in `pinball-core`; browser input, timing, storage, and rendering belong in app adapters. The core never depends on NSH or the browser.
- Route new input devices through the same gameplay actions. Extend rules and table features at their domain boundary instead of adding device-specific branches or duplicating rules in the UI.
- Keep contracts small and preserve observable behavior when substituting an implementation. Pass time and I/O boundaries explicitly where the caller needs to control them. Prefer concrete Rust types and enums; introduce a trait only for a real substitution boundary.

## Tests

- Put Rust tests in each crate's `tests/`, with one root per subsystem (for example `tests/physics.rs`). Split a root into `tests/<subsystem>/<case>.rs` when needed. Do not put inline test modules in `src/`.
- Exercise public APIs and observable behavior: ball paths, scores, state transitions, persistence, and what players see or can do. Build scenarios with real inputs and deterministic simulation ticks. Do not expose private state just to assert it or test forwarding.
- Keep domain tests in-memory and under 500 ms per test. Bound every wait. Browser and storage tests may use real I/O, isolated in a fresh test-owned browser profile or temp directory. Never use the player's state or session.
- Exercise the changed behavior and its directly affected callers. Use `ripwire-rs --test-gate` where available, including explicit paths for untracked files. When static analysis cannot see a browser or event dispatch path, verify that path through the packaged app.

## Input and rendering

- Preserve Windows Space Cadet's default gameplay keys. Keyboard and touch feed the same rules; neither device, render cadence, nor sound gets to decide a shot or award.
- Verify rendering and controls on the packaged `/pinball/` page in a browser. Check the visible playfield, HUD, and press/hold/release outcomes rather than DOM wiring or emitted frame bytes. Emulation does not replace the physical iPhone Safari and Android Chrome release checks.

## Verification

- Run `mise run rust` for formatting, Clippy, Wasm compilation, and tests. Run `mise run web` and smoke the packaged page for browser-facing changes.
- Update the existing player documentation when keys or other player-visible behavior change. Keep the GitHub Pages package static and all app code in Rust.
