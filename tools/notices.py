"""Collect license texts from the exact Rust web build without shipping host paths."""
from collections import defaultdict
from pathlib import Path
import json
import subprocess


MANIFEST = "app/.nsh/rust-describe/Cargo.toml"
PACKAGE = "nsh-app-pinball-app-rust-web"
TARGET = "wasm32-unknown-unknown"
OUTPUT = Path("dist/Pinball/THIRD_PARTY.txt")

# These crate archives declare MIT in their manifests but omit the upstream
# license file. The source revisions and notices are in docs/provenance.md.
MIT_HEADERS = {
    ("taffy", "0.16.1"): "Copyright (c) 2018 Visly Inc.\nCopyright (c) 2026 Taffy Authors",
    ("rust-i18n-support", "4.2.4"): "Copyright (c) 2021 Longbridge",
    ("wuff", "0.2.10"): "Copyright (c) 2013-2017 by the WOFF2 Authors.\nCopyright (c) 2025 by Nico Burns.",
    **{("ratex-" + part, "0.1.16"): "Copyright (c) erweixin"
       for part in ("font", "layout", "lexer", "parser", "types")},
}


def cargo(command, *args):
    return subprocess.check_output(
        ["cargo", command, "--manifest-path", MANIFEST, "--locked", *args],
        text=True, timeout=180,
    )


def web_crates():
    data = json.loads(cargo("metadata", "--format-version", "1", "--filter-platform", TARGET))
    packages = {(p["name"], p["version"]): p for p in data["packages"]}
    tree = cargo("tree", "-p", PACKAGE, "--target", TARGET, "--edges", "normal,no-proc-macro",
                 "--prefix", "none", "--format", "{p}")
    keys = {(name, version.removeprefix("v")) for name, version, *_ in
            (row.split() for row in tree.splitlines())}
    return {k: packages[k] for k in sorted(keys)
            if k[0] not in {PACKAGE, "pinball-core", "pinball-app"}}


def source_files(package):
    return sorted(file for file in Path(package["manifest_path"]).parent.iterdir()
                  if file.is_file() and file.name.lower().startswith(
                      ("license", "licence", "copying", "notice")))


def assemble(crates):
    # Use the standard license text already in the local Cargo sources.
    template = next(k for k in crates if k[0] == "cfg-if")
    source = Path(crates[template]["manifest_path"]).parent
    apache = (source / "LICENSE-APACHE").read_text().strip()
    mit = (source / "LICENSE-MIT").read_text().split("\n\n", 1)[1].strip()
    sections = defaultdict(list)
    sections[apache].append("Rust standard library")
    index = []
    for key, package in crates.items():
        label = " ".join(key)
        license_id = package["license"]
        assert license_id, f"Missing license declaration for {label}"
        index.append(f"{label} | {license_id} | {package['repository'] or 'https://crates.io/crates/' + key[0]}")
        files = source_files(package)
        if files:
            for file in files:
                sections[file.read_text().strip()].append(f"{label} ({file.name})")
        elif "Apache-2.0" in license_id:
            sections[apache].append(label)
        elif key in MIT_HEADERS and license_id == "MIT":
            sections[MIT_HEADERS[key] + "\n\n" + mit].append(label)
        else:
            raise ValueError(f"Review missing notice for {label}")
    return index, sections


def main():
    index, sections = assemble(web_crates())
    title = "Ion Harbor Pinball | Third-party notices"
    intro = "Rust web dependencies. The generated browser runtime also includes its own LICENSES.txt."
    parts = [title, intro, "\n".join(index)]
    for text, packages in sections.items():
        parts.extend(["-" * 72, "\n".join(packages), text])
    OUTPUT.write_text("\n\n".join(parts) + "\n")
    print(f"Collected notices for {len(index)} web dependencies")


if __name__ == "__main__":
    main()
