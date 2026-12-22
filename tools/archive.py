"""Create a portable copy of the checked Pages build with its project path."""
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

SITE = Path("dist/Pinball")
ARCHIVE = Path("dist/Ion-Harbor-Pinball.zip")
INSTRUCTIONS = """Ion Harbor Pinball

Extract the whole archive. From the directory containing this file, run

    python3 -m http.server 4173 --bind 127.0.0.1

On Windows, replace python3 with py. Open http://127.0.0.1:4173/pinball/
in a browser. Once the table loads, you can stop the server with Ctrl+C
and finish the game offline.

Hold Space, the launch pad or the ball in the right-hand launch lane.
Watch the side lights fill and release to shoot. A quick tap works too.
Flip with Z and / or the two flipper pads. Use the pads together or
lift either thumb first. Unmute plays a short confirmation chime.
Tap the left or right third of the playfield to nudge in that direction.
Tap the middle to nudge up. The keys are X, Up and . for left, up and right.
Three quick nudges tilt the table. Esc pauses and resumes play.

The next shot and progress appear below the flippers. Catch to see a
gold path. Release, then flip at the gold ring. Gold chevrons show where
to catch. Switches 1 and 2 return right. Switches 3 through 6 return left.

The mission shot pulses gold. Drains keep progress and refill the tank.
Empty fuel, a tilt or a new game ends the mission.

Release either catch and flip on blue. Clear the spinner at the top of
the ramp for a full 33 seconds on any return. Green arrows light the ramp
at 11 seconds. Reduce Motion keeps the cues steady.

Try Target Practice

1. Charge fully. Hold left through launch and the first catch.
2. Release left and flip left on blue. Hold right once on the ramp.
3. Release right, wait for the green tip, then flip and hold.
   Leave left released so Orbit feeds the bumpers. Repeat for eight hits.

Aim just before or after blue on the right for the gold Medal targets.
Tap at the green tip for the far lanes or the purple tip for left hazards.
Leave both flippers down through the gate, then catch on the same side.

Try the ramp gate after a mission. Once the ball enters the blue ramp,
press left. Hold left alone for orange targets or both for red hazards.
Catch either return on the left. Hold right alone for a right catch.
To switch sides, tap right on blue. For an angled shot, leave both arms
down until the ball exits left, then hold left. A straight shot stays right.

Open How to play (Menu on a phone) and choose Shot map. Pick a flipper
and compare earlier and later shots. From a right catch, flip before the
blue mark to reach the upper bumpers. Flip at red for pocket 2. Aim
through the opening from below. A fast shot across the rim can skip by.
Watch the exit arrows and catch on the left for 1 or 3, right for 2.

Ramps score at the crest. Watch the gold chevrons for a short shot.
A short Orbit feeds left and a short Hyperspace feeds right.

If Unmute stays silent on an iPhone or iPad, try Use audio clips in
the Guide when available. Listen for the test chime.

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
