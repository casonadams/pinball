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

Hold and release Space or the launch pad to start.
Flip with Z and / or the two flipper pads.
Use X, Up and . to nudge. Esc pauses and resumes play.
See How to play for the missions and shot guide.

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
