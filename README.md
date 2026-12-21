# Ion Harbor Pinball

A single-player space pinball table for the browser. Work the flippers, start missions and beat your best three-ball score. The table, artwork and sound run locally in Rust and WebAssembly.

![Ion Harbor Pinball after a 75,000-point skill shot with both reflex shots lit](docs/table.webp)

## First launch

Hold **Space** or the bright launch pad. Release for a shot. A short tap sends the ball back through the skill switches. Try full power to reach the upper bumpers.

**Time your flip.** The ball rolls down a resting flipper toward the drain. Hold a flipper up early to catch a return, release to let the ball roll, then press again near the tip for a stronger shot. Only the rising stroke drives the ball upfield.

Aim for the three orange targets on the left, then shoot the blue **Ramp** to start a mission. At Cadet rank the bottom target selects **Target Practice**. Hit the marked bumpers eight times to earn 500,000 mission points. Gold arrows and rings mark the next useful contact.

| Action | Keyboard | Touch |
| --- | --- | --- |
| Charge and launch | Hold and release `Space` | Hold and release the launch pad |
| Left and right flippers | Hold `Z` and `/` independently | Hold either or both flipper pads |
| Nudge left, up or right | `X`, `↑`, `.` | Tap the corresponding nudge button |
| Pause or resume | `Esc` | Tap **Pause** or **Resume** |
| Guide, scores and bindings | `Tab` and `Enter`, then `Esc` to leave | Open the menu above the table |

Three nudges in quick succession cause a tilt. Scoring and flippers stop for the rest of that ball. Leaving the page, rotating a phone or opening a menu pauses play and clears held controls. Choose **Resume** to continue.

<details>
<summary>Playing on a phone</summary>

<img src="docs/phone.webp" alt="Portrait playfield with a charge pad between the two flipper pads and three separate nudge buttons" width="390">

Keep both thumbs below the playfield in portrait. Rotate to landscape to move the flippers to the lower corners. The game fits a usable area of 360 × 600 or 600 × 360 CSS pixels.

<img src="docs/landscape.webp" alt="Landscape play with the left flipper held, the table centered and the score and mission to either side" width="600">
</details>

## Building a score

- **Fuel.** Cross the six green switches below the mission targets. Their refill levels decrease from left to right. Each crossing is worth 500 base points, even with a full tank. Complete the green bank at the top or pass through the bonus lane to fill up.
- **Reflex shots.** A skill shot lights both green rings for five seconds. A ramp return can replace the normal award with 25,000. Hyperspace adds 25,000 to its ordinary award. Starting a mission takes precedence over a ramp reflex.
- **Hyperspace.** The purple chute can raise a center post, light an extra ball at either outlane and activate the Gravity Well. Collect the well for 50,000.
- **Wormholes.** Follow a cyan ring to the selected numbered pocket for a replay. A different pocket sends the ball to the selected exit.
- **Drains.** A ball that drains in its first five seconds on the field gets one automatic save. A normal drain pays a 10,000-point crash bonus plus banked awards. **New game** starts a fresh run.

**High scores** keeps the ten best finished games in this browser. **Key bindings** lets you reassign the six gameplay keys or reset them. Scores, bindings and **Mute** survive reloads when browser storage is available. An unfinished game ends on reload. Once the table has loaded, you can finish and restart offline.

## Run locally

Install [mise](https://mise.jdx.dev/), [rustup](https://rustup.rs/), Python 3.10 or newer, Clang with Wasm support, LLVM and rsync. Run these commands from the repository root.

```sh
mise install
mise run serve
```

Open [the game at /pinball/](http://127.0.0.1:4173/pinball/). To build without starting a server, run `mise run web`. The static site is in `dist/Pinball/` and expects the project path `/pinball/`.

For a portable copy, run `mise run zip` with Node.js installed. Extract `dist/Ion-Harbor-Pinball.zip` on the other computer and follow `PLAY.txt`. The extracted game only needs Python 3 to serve the files and a browser to play.

| Check | Coverage |
| --- | --- |
| `mise run rust` | Formatting, Clippy, Wasm compilation and Rust scenarios |
| `mise run test-traces` | Native and Wasm simulation at three frame cadences |
| `mise run test-web` | Packaged entry, assets, project path and file inventory |
| `mise run test-browser` | Desktop and touch playthroughs in fresh Chrome profiles |
| `mise run test-timing` | One minute of frame intervals and painted flipper response |

Build the web package before the last three checks. The trace, package and browser checks use Node.js. The browser checks use Chrome, with `CHROME_BIN` available to select its executable. The test tooling never ships to players.

## Project and release

[pinball-core](crates/pinball-core/src/lib.rs) owns fixed-step simulation, table contacts and rules. [The NSH app](app/src/lib.rs) handles input, timing, sound, storage and rendering. [Provenance](docs/provenance.md) lists the sources of the artwork, audio and web runtime.

The [workflow](.github/workflows/deploy.yml) verifies pushes and pull requests. Set the repository's Pages source to **GitHub Actions**. Enable `PINBALL_RELEASE_READY=true` in repository variables only after the [release checklist](docs/verification.md) passes. A default-branch run can then deploy the checked package.

Ion Harbor is an independent game. It has no affiliation with Microsoft or Maxis.
