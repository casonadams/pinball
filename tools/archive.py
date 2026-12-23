"""Create a portable copy of the checked Pages build with its project path."""
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

SITE = Path("dist/Pinball")
ARCHIVE = Path("dist/Ion-Harbor-Pinball.zip")
INSTRUCTIONS = """Ion Harbor Pinball

Extract the whole archive. From the directory containing this file, run

    python3 -m http.server 4173 --bind 127.0.0.1

On Windows, use py instead of python3. Open http://127.0.0.1:4173/pinball/
Once the table loads, you can stop the server with Ctrl+C and play offline.

Controls

Hold Space, the launch pad or the ball in the right lane. Watch the side
lights fill and release to launch. A quick tap works too.
Flip with Z and / or the two pads. You can lift either thumb first.
Tap the left, middle or right third of the table to nudge left, up or right.
The matching keys are X, Up and period.
Three quick nudges tilt the table. Esc pauses and resumes play.

Catch or shoot

The side return feeds straight onto the lowered flipper. Flip as the ball
rolls past a mark, or hold early to catch it at the hinge. Gold chevrons
show where to catch. Switches 1 and 2 return right, 3 through 6 return left.
From a catch, follow the gold path. Release and flip at the ring.
Aim for blue at 0.53 seconds or the tip at 0.68 seconds after release.
Open How to play (Menu on a phone) and choose Shot map.

Watch the goal below the flippers and the gold pulse on the table.
A drain keeps progress and refills the tank. A tilt, empty fuel or a new
game ends the mission. Clear the green spinner on the blue ramp to refill
to 33 seconds. The ramp lights at 11 seconds. Reduce Motion keeps cues steady.

Try Target Practice

1. Charge fully. Hold left through launch and the first catch.
2. Release left and flip left on blue. Hold right once on the ramp.
3. Release right, wait for the green tip, then flip and hold.
   Leave left released so Orbit feeds the bumpers. Repeat for eight hits.

Choose a return

Hold right on the blue ramp to catch right. Hold left alone for orange
targets or both for red hazards. Catch either bank shot on the left.
Tap right on blue and keep both down for an angled exit to the left.
A straight ramp shot stays right. Ramps score at the crest. A short Orbit
feeds left and a short Hyperspace feeds right.

Flip at the green tip for the far lanes or the purple tip for left hazards.
Keep both down through the gate and catch on the shooting side.
Flip before blue from the right for bumpers, just before or after blue
for medals, or at red for pocket 2. Enter pockets from below. Follow the
exit arrows to catch on the left for 1 or 3 and on the right for 2.

The score starts at 0 and uses commas to group thousands.
Unmute plays a chime. If silent on iPhone or iPad, try Use audio clips
in the Guide when available. Look for Build below Key bindings on desktop
or in Menu > Guide on a phone. A plus means the build has local changes.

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
