"""Assemble the replacement pack outside the checkout using pinned local Git objects."""

import argparse
import io
from pathlib import Path
import shutil
import subprocess
import tarfile

ROOT = Path(__file__).resolve().parents[1]
SOURCES = {
    "larp": "a0e6829d7df95783817d40aafd3ab990bb59ebae",
    "vodka": "b41937665944205050d39aca516887a53b2796c9",
    "darner": "c956dc345a9323b2cdf6d6a23737451b48a2eb9c",
    "ocean": "def498481da865f02798b0f9613e3272deb5dbab",
    "gim": "017346815ce015fb85a520ad215ef08f65b1b766",
}


def sources(revision):
    data = subprocess.check_output(
        ["git", "archive", "--format=tar", revision, "shaders/replace"], cwd=ROOT
    )
    with tarfile.open(fileobj=io.BytesIO(data)) as files:
        return {
            Path(item.name).name: files.extractfile(item).read()
            for item in files
            if item.isfile() and Path(item.name).parent == Path("shaders/replace")
        }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="New directory for LARP_SHADERS_DIR")
    parser.add_argument("--hdr", type=Path, default=ROOT.parent / "larp-shaders/replace-hdr")
    args = parser.parse_args()
    if not args.hdr.is_dir():
        parser.error("Provide the original ScaryMerge replace-hdr folder with --hdr")
    packs = {name: sources(revision) for name, revision in SOURCES.items()}
    args.output.mkdir()
    out = args.output / "replace"
    out.mkdir()
    shutil.copytree(args.hdr, args.output / "replace-hdr")
    with (args.output / "sources.txt").open("w", encoding="utf-8") as report:
        for name, files in packs.items():
            for file in sorted(files):
                if (out / file).exists():
                    continue
                if file.endswith((".hlsli", ".h")):
                    (out / file).write_bytes(files[file])
                elif file.endswith(".hlsl"):
                    # Keep binding metadata with the shader that supplied it.
                    for ext in (".hlsl", ".interface", ".views"):
                        member = file[:-5] + ext
                        if member in files:
                            (out / member).write_bytes(files[member])
                    print(file, name, file=report)


if __name__ == "__main__":
    main()
