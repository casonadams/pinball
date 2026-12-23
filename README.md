# Ion Harbor Pinball

A single-player space pinball table for the browser. Link three elevated shots, take on 17 missions and climb from Cadet to Fleet Admiral. The table, artwork and sound run locally in Rust and WebAssembly.

![A ball caught on the right flipper during Re-entry Training. The gold path points at Orbit and the display below the flippers shows progress.](docs/table.webp)

## First launch

Hold **Space**, the bright **Hold to launch** pad or the ball in the right-hand launch lane. Watch the charge climb and the lights fill along both sides of the table. Release to shoot. A quick tap works too.

**Try a full launch with both flippers down.** As the ball climbs the right lane, hold right. Watch it follow the bend, pass through the gold gate and bank off the top red plate. Keep holding to catch the return on the right flipper.

A short pull rolls back down the lane and lights up to six skill switches. **Watch for gold chevrons under the receiving flipper.** A tap or switch 1–2 returns right. Switches 3–6 send the ball across the open field to the left. Aim for switch 3 for 75,000 points. You can collect one skill award per ball.

When choosing a mission, charge to **100%** and hold a flipper while releasing the launcher to aim for a particular orange target. The plunger shows the expected opening. A nudge can change which target you hit.

| Flipper held at release | First catch | Cadet mission | After starting the mission |
| --- | --- | --- | --- |
| Left | Left | Target Practice | Hit the marked bumpers eight times |
| Neither or both | Right | Re-entry Training | Cross three upper lanes |
| Right | Right | Launch Training | Make three more ramp shots |

### Play through Target Practice

1. Charge fully, hold left and release the launcher. **Keep holding left** until the ball settles at the hinge.
2. Release left. When the ball reaches the **blue mark**, just over half a second later, flip left again. Clear the ramp crest to start the mission. Once the ball is on the ramp, switch to holding right to catch the return.
3. Release right again. Wait about two thirds of a second for the **green tip**, then flip and hold. Leave the left flipper released so Orbit feeds the bumpers. Two clean Orbits can get all eight hits.
4. Collect **500,000** and six rank cells. Shoot Orbit again, this time holding left **after the ball enters**. The gate sends the ball toward the multiplier targets and the next mission. Catch on the left.
5. From the left catch, release and flip at the **purple tip** for Hyperspace. Hold right during the ride to refuel, collect the lit bonus lane and catch on the right. Use the blue mark to start the next mission.

Only the rising flipper drives a shot. A resting flipper lets the ball roll toward the drain. A raised one can catch it. Gold arrows and rings show mission targets. Fill the gold arc above the ship to earn a promotion. Hitting all three orange targets before starting a mission selects the special mission for your rank.

### Read the next shot

The inlane is the return path between the red slingshot and the outside drain. With the flipper down, the ball rolls straight from the guide onto the flipper. Flip as it rolls past a mark for a moving shot, or **hold the flipper up early** to settle the ball at the hinge and take your time.

**Try a rolling shot.** After a blue ramp shot, let the return roll onto the lowered flipper. Flip as the ball reaches the near edge of blue to shoot the ramp again. Wait until the ball is just past blue for Hyperspace on the left or Orbit on the right. On a fast return those two choices can be just two frames apart at 60 Hz.

Look just below the flippers for the current objective and progress. A gold pulse marks the mission shot. **Catch the ball** to see a dotted gold path for one suggested shot. Release the flipper and the path clears. A small gold ring stays on the moving flipper. Flip again as the ball reaches the ring. The shot depends on your timing.

The path can be a setup for the next shot. For example, Orbit carries the ball to the upper lanes, where an actual crossing counts toward Re-entry Training. Watch for instructions to change a gate during the ride. In portrait the instructions sit between the playfield and the controls.

**After a drain**, launch again to continue the mission with fresh fuel. The current stage, hits and lowered targets carry over. If you have only selected a mission, the opening pass keeps your choice. You can still change it by hitting an orange target before you start. Fuel and timed mission features wait at the launcher. A tilt or empty tank ends an active mission. Game over ends the run.

### Refill from either flipper

**Shoot the blue center ramp.** Let the ball settle on either raised flipper. Release, then flip again on the blue mark, about **0.53 seconds** later. The [green spinner between the bumpers](docs/refuel.webp) fills the tank to **33 seconds** as the ball clears the crest. Every exit works. A ball that rolls back short earns nothing.

At **11 seconds** the clock turns gold and green arrows light the ramp. Catch the ball for an aim line, or open **Menu → Shot map** for the refill shot. At six seconds the clock turns orange. Your mission progress stays below the flippers. Reduce Motion keeps the blade and highlights steady.

Hold right for the usual return. If the Gravity Well is lit in front of the ramp, shoot blue to collect it, catch right and shoot blue again.

The six green switches above Orbit give top-ups in either direction, from full on the left to one-sixth on the right. The bonus lane and a complete set of green targets at the top also refill the tank. At zero, an active mission ends. You can select another and use one ramp shot to refill and start it.

### Aim past the ramp

For a clear shot through to the **upper bumpers**, release a right catch and flip before blue. From a left catch, flip just past blue. A later right shot can bank off the outside wall beside pocket 3 and reach the blue targets at the top.

**To reach the [upper right](docs/corner.webp)**, aim through the gap between the cyan bumper and the pink plates. From a left catch, flip between blue and the purple tip. For the middle red plate, keep left raised to catch on the left. A little earlier hits the top red plate and a little later hits the bottom. Add right after either of those hits to catch on the right. Flip later still for pink.

From a right catch, a short backhand just past the red mark can reach the low red plate. Keep right raised and add left after the hit. Once the ball settles on the left, release right. For a wider timing window, shoot the blue ramp and hold both flippers during the climb to sweep all three red plates.

Open **How to play → Shot map** from the table or the phone menu. Choose a catch and use the arrows to compare 32 shots. The gold line follows a simulated ball to the relevant switch, impact, crest or turnaround. Your live game stays paused. The [target guide](docs/target-audit.md) lists tested timing windows and which returns reach each bank.

| Aim | From a left catch | From a right catch |
| --- | --- | --- |
| Side pocket | Yellow mark for 1, about 333 ms | Red mark for 2, about 333 ms |
| Pocket 3 | Just past yellow, about 375 ms | Just before the green tip, about 650 ms |
| Orange flag | Past yellow, about 417 ms | Past red, about 383 ms |
| Black hole | Past yellow, about 433 ms | Past blue, about 592 ms |
| Space Warp | Before blue, about 467 ms | Past blue, about 583 ms |
| Upper bumpers | Just past blue, about 567 ms | Before blue, about 458 ms |
| Red corner | Between blue and purple, 608–625 ms | Low or middle plate past red, 400–408 ms |
| Pink boosters | Before the purple tip, 633–650 ms | Just past red, 375–392 ms |
| Launch ramp | Blue, about 533 ms | Blue, about 533 ms |
| Long rail | Purple tip for Hyperspace, about 675 ms | Green tip for Orbit, about 675 ms |

These times start when you release a settled catch. A moving return reaches the marks at a different speed. On tall phones the strip above the pads names the held flipper and lists shots in order from hinge to tip.

Approach a numbered pocket from below through its opening. A fast shot can skip across the edge. The ball can also pass behind a pocket or roll downhill without warping.

A shot across a ramp entrance stays on the bed. An aligned shot starts climbing, slows on the incline and earns credit at the crest. **A short shot rolls back.** Look for the gold chevrons. An early shot at the blue ramp from a catch rolls back toward the opposite flipper. Catch a short Hyperspace on the right and a short Orbit on the left.

<img src="docs/shot-map.webp" alt="Shot map showing the 533 ms shot from the right flipper to the green spinner at the top of the ramp" width="320">

### Choose a return

The gates let you change the path while the ball is riding a rail. Watch the arrow on the track and the hint beside or below the table.

**Try alternating flippers in Launch Training.** Charge fully, hold right and release the launcher. Catch right, release and tap right on blue. Leave both flippers down until the ball exits the ramp to the left. Catch left, release and flip left on blue. Hold right for the outside return. Repeat the pair to finish the mission.

| Shot | During the ride | Where to catch |
| --- | --- | --- |
| Blue ramp | Keep right held for the normal return | Right |
| Blue ramp | Tap the blue mark from the right. On an angled shot, keep both flippers down until the ball exits toward the left. Straighter shots stay on the outside rail. | Left on the cross, otherwise right |
| Blue ramp | Press left **after entry**, then release right for the orange mission targets | Left |
| Blue ramp | Press left **after entry** and hold both for the right hazard targets and bonus lane | Left |
| Orbit | Hold right alone for the first upper lane and bumpers | Right |
| Orbit | Tap at the green tip. Keep both down through the gate for the middle and far lanes | Right |
| Orbit | Hold left at the crest to hit the multiplier targets | Left |
| Hyperspace | Hold left alone for the regular return | Left |
| Hyperspace | Tap at the purple tip. Keep both down through the gate for the left red hazards | Left |
| Hyperspace | Hold right to cross the full fuel switch and bonus lane | Right |

For **Science**, finish Target Practice and take the orange ramp exit. Catch on the left, shoot Hyperspace and hold right to refuel. Start Science with another blue ramp.

1. Shoot Orbit and hold left at the crest to drop the three blue targets. Catch left, then take the Hyperspace refuel exit back to the right.
2. Take the orange ramp exit to hit the gold targets. Catch left and refuel the same way.
3. Shoot Orbit and hold right alone for the three pink targets. This route works even if you already spent the right kickback. You can also drop the pink targets first. Checked slots let the ball pass.

<details>
<summary>Mission guide for all nine ranks</summary>

At full charge, the flippers aim for different orange targets. To select the special mission, hit all three before accepting at the blue ramp. A short launch, a right catch and the orange ramp exit give you a way to do this on a fresh ball. Watch the mission name before shooting the ramp again.

| Rank | Left | Neither or both | Right | All three targets |
| --- | --- | --- | --- | --- |
| Cadet | Target Practice | Re-entry Training | Launch Training | Science |
| Ensign or Lieutenant | Alien Menace | Rescue | Bug Hunt | Secret |
| Captain or Lt. Commander | Black Hole Threat | Space Radiation | Stray Comet | Cosmic Plague |
| Commander or Commodore | Doomsday Machine | Recon | Satellite Retrieval | Time Warp |
| Admiral or Fleet Admiral | Time Warp | Secret | Cosmic Plague | Maelstrom |

**Ensign and Lieutenant**

- **Alien Menace** needs three different upper lanes, then eight bumper hits. Hold right on the first Orbit. Tap right on the next one and leave both arms down through the gate to reach the other two lanes. Return to holding right for bumpers.
- **Rescue** needs the three pink targets, then Hyperspace. From the right, flip at the green tip and hold for a sweep of the pink bank. If only the top pink target remains, tap at the green tip and keep both flippers down until the far exit. **Bug Hunt** counts 15 target hits. The multiplier exit on Orbit gives you several in one pass.
- **Secret** sends you through the yellow, red and green pockets in that order. The cyan replay ring can point to a different pocket. Follow the gold mission arrow.

**Captain and Lt. Commander**

- **Black Hole Threat** needs all three launch lanes below the cyan bumper, then the black hole under the blue targets. Take the red ramp exit, catch left, then flip just past blue for the middle lane. From another left catch, flip a fraction later for the right lane. Both flippers can reach the black hole.
- **Space Radiation** needs the left red bank, then any wormhole. Tap at the purple tip and keep both flippers down through the gate. Catch left for pocket 1. **Stray Comet** needs the right red bank, then Hyperspace. Hold both flippers after entering the ramp to sweep the right bank.
- **Cosmic Plague** needs 75 turns of the orange flags. Shoot past the red mark on the right. A rebound can spin the same flag twice. Then shoot across the pink Space Warp star just left of the ramp. The green spinner is for fuel only.

**Commander and Commodore**

- **Doomsday Machine** needs three trips through the outlanes. Relight a spent kickback by finishing its hazard bank before you risk that side again.
- **Recon** counts 15 lane passes. Alternate the red ramp exit and the Hyperspace refuel exit to cross several lanes on each trip. **Satellite Retrieval** needs three hits on the lone bumper. Use Orbit with left released.
- **Time Warp** needs 25 slingshot rebounds. Flip near the hinge and shoot the blue ramp to refuel between sets. After the last hit, take the ramp to go forward a rank and gain 12 cells. Finishing at Hyperspace sends you back a rank.

**Admiral and Fleet Admiral**

**Maelstrom** pays 5,000,000 for eight stages. Drop three targets, hit three spot targets, cross five lanes, refuel, shoot the ramp, spin a flag, enter any wormhole and finish at Hyperspace. A ramp refill clears the fuel stage. Shoot the ramp again for the next stage. Once the blue targets are down, take the red ramp exit to set up a left catch for Hyperspace.

</details>

## Controls

| Action | Keyboard | Touch |
| --- | --- | --- |
| Charge and launch | Hold and release `Space` | Hold and release the launch pad or the ball in the launch lane |
| Left and right flippers | Hold `Z` and `/` independently | Hold either or both flipper pads |
| Nudge left, up or right | `X`, `↑`, `.` | Tap the left, middle or right third of the playfield |
| Pause or resume | `Esc` | Tap **Pause** or **Resume** |
| Guide, scores and bindings | `Tab` and `Enter`, then `Esc` to leave | Open the menu above the table |

Tap the **left** or **right** side of the table to push the ball that way. Tap the **middle** to push it up. You can also click with a mouse. When the ball is free on the table, each tap nudges once on release.

A pair of arrows flashes along the rail. Amber arrows warn that a third quick nudge will tilt the table and stop scoring and flippers for the rest of that ball.

Leaving the page, rotating a phone or opening a menu pauses play and clears held controls. Choose **Resume** to continue.

**Which version am I playing?** Look below **Key bindings** on desktop or open **Menu → Guide** on a phone. **Build** shows the short Git commit. A trailing `+` marks local changes. A build from a source archive shows the package version instead.

<details>
<summary>Playing on a phone</summary>

<img src="docs/phone.webp" alt="Portrait playfield with the ball caught on the left flipper, a gold aim line and shot instructions just above the flipper pads" width="390">

Keep both thumbs below the playfield in portrait. Rotate to landscape to move the flippers to the lower corners. You can tap the table with a spare finger while holding either or both flippers. Drags, canceled touches and sliding a thumb off a pad won't nudge the ball.

Hold the launch pad until the charge meter fills. You can change your aim with the other thumb. Lift the launcher thumb to fire. An interrupted pull cancels safely.

Lift either thumb first or both at once. A flipper stays raised while a finger on that pad or its key is still held. The game fits a usable area of 360 × 600 or 600 × 360 CSS pixels.

Sound starts with a player gesture. **Unmute** plays a short chime. If the speaker turns orange, tap it to retry playback.

On an iPhone or iPad, if **Unmute** stays silent, open **Menu → Guide → Use audio clips**. Listen for the test chime. This choice lasts until you reload the page or choose **Use automatic sound**. On versions without audio session support the game already uses clips. Check media volume, the selected output and site permissions if both are silent. Playback can pause other audio. Mute the game to release its audio session.

<img src="docs/landscape.webp" alt="Landscape play with the right flipper held, the table centered and the score and mission to either side" width="600">
</details>

## Building a score

Your score starts at **0**. A full launch with both flippers down and a clean right catch earns **16,750**. The current score and best score both use commas to group thousands.

- **Combo.** Make Orbit, Ramp and Hyperspace in any order for 100,000. Each new route gives you six seconds to add a different one. The three lamps at bottom right show which routes you have made.
- **Lane lights.** Tap left or right to move the lights in both three-lane rows. Filling a row doubles the corresponding bumper value up to ×8. Each level lasts a minute. Mission goals count physical lane passes.
- **Kickbacks.** Each green side lane kicks the ball back once. Complete that side’s red hazard targets to relight it.
- **Fuel.** [Refill from either flipper](#refill-from-either-flipper) to keep the mission going. The green switches below the mission targets score 500 base points even with a full tank.
- **Reflex shots.** A skill shot lights both green rings for five seconds. A ramp return can replace the normal award with 25,000. Hyperspace adds 25,000 to its ordinary award. Starting a mission takes precedence over a ramp reflex.
- **Hyperspace.** The purple chute pays points, then a jackpot. Further entries raise the center post, light an extra ball at either outlane and activate the Gravity Well. Collect the well for 50,000. Keep right released during the ride for a normal left return.
- **Wormholes.** Follow a cyan ring to the selected numbered pocket for a replay. A different pocket sends the ball to the selected exit. Watch for a ring and arrows at that exit. Hold left to catch the return from 1 or 3, or right for 2.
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
| `mise run test-traces` | Check for missing flipper routes, compare native and Wasm replays at three frame cadences and play all 17 missions across the climb to Fleet Admiral and alternate paths |
| `mise run test-web` | Packaged entry, assets, project path and file inventory |
| `mise run test-browser` | Desktop and touch playthroughs in fresh Chrome profiles, including missed pointer events and button-only controls |
| `mise run test-missions` | The full plunge and four red-corner shots, painted aim guides, both low-fuel shots, a mission spanning two balls, a pocket redirect, a rollback, four Cadet awards including Science, every gate, Ensign promotion and the start of Bug Hunt with keys and touch |
| `mise run test-timing` | One minute of frame intervals and painted flipper response |
| `cargo run --release --locked -p pinball-core --example targets` | Print the direct and follow-up windows for every playfield contact from each catch |
| `cargo run --release -p pinball-core --example openings` | Compare 9,361 scripted openings without nudges |
| `cargo run --release -p pinball-core --example openings -- --plunges` | Check the full range of pulls at 0.1 ms intervals, including rail clearance, scoring, drains and the indicated skill catches |
| `cargo run --release -p pinball-core --example openings -- --routes` | Compare upper-right visits after a flip, automatic lifts, flipper use, fuel gains, empty tanks, returns by route, shot height, pocket entries, repeated shots and time in open play |
| `cargo run --release -p pinball-core --example openings -- --full` | Check flipper balance across 1,177 full-power starts without a held flipper |
| `cargo run --release -p pinball-core --example openings -- --steady` | Check for repeat loops when the player flips at the same height on every return |
| `cargo run --release -p pinball-core --example openings -- --aimed` | Vary every shot timing in the three starter missions from a catch |

Run `mise run web` before the package and browser checks. The trace, package and browser checks use Node.js. The browser checks use Chrome, with `CHROME_BIN` available to select its executable. The test tooling never ships to players.

## Project and release

[pinball-core](crates/pinball-core/src/lib.rs) owns fixed-step simulation, table contacts and rules. [The NSH app](app/src/lib.rs) handles input, timing, sound, storage and rendering. [Provenance](docs/provenance.md) lists the sources of the artwork, audio and web runtime.

The [workflow](.github/workflows/deploy.yml) verifies pushes and pull requests. Set the repository's Pages source to **GitHub Actions**. When the browser build is ready, enable `PINBALL_RELEASE_READY=true` in repository variables. A default-branch run can then deploy the checked package. Track device checks and the live smoke test in the [release checklist](docs/verification.md).

Ion Harbor is an independent game. It has no affiliation with Microsoft or Maxis.
