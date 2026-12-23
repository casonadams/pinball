# Ion Harbor Pinball provenance

The public name and artwork are specific to this project. The historical specification records design references. The package uses no Windows game executable, tables, textures, fonts, audio clips or logos. No claim of trademark clearance or endorsement is made.

## Player-facing material

| Material | Source | Packaging |
| --- | --- | --- |
| Playfield, cabinet and space backdrop | [Cabinet](../app/src/art/cabinet.rs), [cosmos](../app/src/art/cosmos.rs) and [drawing primitives](../app/src/art/ink.rs) | Original Rust geometry, gradients and deterministic star positions |
| Raised tracks, gates, ball, flippers, lamps and awards | [Fixtures](../app/src/art/fixtures.rs), [inlanes and slingshots](../app/src/art/lower.rs), [tracks](../app/src/art/rails.rs), [inserts](../app/src/art/inserts.rs), [effects](../app/src/art/effects.rs) and [moving parts](../app/src/art/live.rs) | Rust drawing code reads table coordinates from the simulation |
| Interactive shot map | [Shot map](../app/src/art/aim.rs) and [shot examples](../app/src/art/aim/shots.rs) | Rust simulates 17 shots from a right catch and 15 from a left catch |
| Fuel spinner | [Blade and approach lights](../app/src/art/spinner.rs) | Original vector artwork placed at the ramp’s scoring switch |
| Mission display, timing ring and suggested shot | [Mission display](../app/src/art/mission.rs), [shot guidance](../app/src/guidance.rs) and [path drawing](../app/src/art/coach.rs) | Original Rust lettering, shapes and indicators. A copy of the current table supplies the suggested path. |
| Wordmark, controls and HUD | [Vector symbols](../app/src/art/symbols.rs) and [theme](../app/src/theme.rs) | The logo uses custom letter paths. Interface text uses the runtime's system font selection |
| Browser and home-screen icon | [Project icon](../app/icon.png) | The project's ball-and-flipper drawing, resized by NSH to 32, 180, 192 and 512 pixels |
| Launch, impact, flipper, nudge, route, mission, promotion, tilt and drain cues | [Sound selection](../app/src/sound.rs), [synthesizer](../app/src/sound/synth.rs) and [browser playback](../app/src/sound/browser.rs) | 26 original waveform sequences generated as 24 kHz mono PCM. Web Audio plays the samples directly. The [mobile fallback](../app/src/sound/browser/media.rs) encodes the same cues as local WAV clips. No recordings or streaming audio |
| [Desktop](table.webp), [portrait](phone.webp), [landscape](landscape.webp), [refill](refuel.webp) and [shot map](shot-map.webp) documentation images | Captures of the packaged game in Chromium at 2× pixel density | Repository only |

## Runtime and notices

The Rust workspace pins the [NSH runtime](https://github.com/longbridge/nsh/tree/v0.10.1) to 0.10.1. NSH produces the HTML, styles, scripts, WebAssembly modules, manifest, syntax data, emoji data and compressed variants. Its browser directory includes `LICENSES.txt`. No handwritten script from `tools/` enters the page.

The first-visit [storage check](../app/src/records.rs) uses `web-sys` 0.3.106 to distinguish an empty profile from a denied read. NSH [packages the browser bindings](https://nsh.dev/docs/web/#browser-apis-from-rust) using `wasm-bindgen` 0.2.129. Normal record writes still use NSH’s app-specific storage namespace.

The [notice generator](../tools/notices.py) reads the generated Cargo workspace after the web build, traverses normal Wasm dependencies of the Rust web target and excludes host-only build tools and procedural macros. It collects source license files into `THIRD_PARTY.txt` at the package root. The list is conservative because the linker can remove unused code. Crates whose archive declares Apache-2.0 but omits the license file use the Apache text from the local Cargo sources. This includes the four NSH crates linked by the web target.

The following MIT crate archives omit their upstream license files. The generator combines the copyright notices at the source revisions below with the local MIT license text. Review the headers when upgrading these dependencies.

| Crate | Upstream notice |
| --- | --- |
| taffy 0.16.1 | [DioxusLabs/taffy](https://github.com/DioxusLabs/taffy/blob/d0ab9cf7344d702d2d24774d31e5237bde989c14/LICENSE) |
| rust-i18n-support 4.2.4 | [longbridge/rust-i18n](https://github.com/longbridge/rust-i18n/blob/5f3ea5ba03395f2f2908e3587e01788cfdfd3555/LICENSE) |
| wuff 0.2.10 | [nicoburns/wuff](https://github.com/nicoburns/wuff/blob/0bb77cb3448100b8f560abf796014c8b85d75e23/LICENSE) |
| ratex-font, ratex-layout, ratex-lexer, ratex-parser and ratex-types 0.1.16 | [erweixin/RaTeX](https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/LICENSE) |

The page manifest declares no custom fonts. The [RaTeX upstream notice](https://github.com/erweixin/RaTeX/blob/9085bdd60c67d5fa1efeb1f46e9b3dcebebf7e54/THIRD_PARTY_NOTICES.txt) separately covers its font resources. Review the generated runtime data and attribution requirements before a public release, including any change to the math or font modules.

[The package check](../tools/check_web.py) validates the project path, expected resources, generated browser modules and notices. It rejects unexpected files and symlinks. Final rights and identity review remains a release step. No license for the project's own source is assigned by these third-party notices.
