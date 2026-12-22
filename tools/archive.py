"""Create a portable copy of the checked Pages build with its project path."""
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

SITE = Path("dist/Pinball")
ARCHIVE = Path("dist/Ion-Harbor-Pinball.zip")
INSTRUCTIONS = """Ion Harbor Pinball

Extract the whole archive. From the directory containing this file, run

    python3 -m http.server 4173 --bind 127.0.0.1

On Windows, use py -m http.server 4173 --bind 127.0.0.1

Open http://127.0.0.1:4173/pinball/ in a browser.
Keep the terminal running while loading the table. Press Ctrl+C to stop it.

Hold Space, the launch pad or the ball in the right-hand launch lane.
Watch the side lights fill and release to shoot. A quick tap works too.
Flip with Z and / or the two flipper pads. Use the pads together or
lift either thumb first. Unmute plays a short confirmation chime.
Tap the left or right third of the playfield to nudge in that direction.
Tap the middle to nudge up. The keys are X, Up and . for left, up and right.
Three quick nudges tilt the table. Esc pauses and resumes play.

Try Target Practice

1. Charge to 100%, hold left, then release the launcher.
2. Let go of left and hold right to catch the return.
3. Release right. Flip again as the ball rolls across the blue mark.
   Hold right through the ramp return.
4. Release right, wait for the green tip, then flip and hold.
   Leave left released so Orbit feeds the bumpers. Repeat for eight hits.

For the gold Medal targets, flip just before or after the blue mark on
the right. For the ramp, flip on blue from either side.

Try the ramp gate after a mission. Once the ball enters the blue ramp,
press left. Hold left alone for orange targets or both for red hazards.
Catch either return on the left. Leave left released for a right catch.

Open How to play (Menu on a phone) and choose Shot map. Pick a flipper
and compare earlier and later shots. From a right catch, flip before the
blue mark to reach the upper bumpers. Flip at red for pocket 2. Aim
through the opening from below. A fast shot across the rim can skip by.
Watch the exit arrows and catch on the left for 1 or 3, right for 2.

Ramps score when the ball clears the crest. A short shot rolls back.
Hold right for a short blue ramp or Hyperspace, left for a short Orbit.

If Unmute stays silent on an iPhone or iPad, try Use audio clips in
the Guide when available. Listen for the test chime.

The app needs a web server for WebAssembly and project-relative paths.
It can finish a game offline once loaded.

See pinball/THIRD_PARTY.txt and pinball/browser.*/LICENSES.txt for notices.
"""


def main():
    files = {f"pinball/{file.relative_to(SITE).as_posix()}": file.read_bytes()
             for file in sorted(SITE.rglob("*")) if file.is_file()}
    assert "pinball/index.html" in files, "Build the web package first"
    files["PLAY.txt"] = INSTRUCTIONS.encode()
    with ZipFile(ARCHIVE, "w") as package:
        for name, data in files.items():
            # Fixed timestamps and permissions for repeatable archives.
            item = ZipInfo(name)
            item.external_attr = 0o100644 << 16
            package.writestr(item, data, compress_type=ZIP_DEFLATED, compresslevel=9)
    with ZipFile(ARCHIVE) as package:
        assert set(package.namelist()) == set(files)
        for name, data in files.items():
            assert package.read(name) == data, name
    print(f"Verified {len(files) - 1} site files in {ARCHIVE}")


if __name__ == "__main__":
    main()
