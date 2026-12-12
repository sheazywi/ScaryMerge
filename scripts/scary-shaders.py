"""Assemble the replacement pack outside the checkout using pinned local Git objects."""

import argparse
import io
import os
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


def compile_variants(root, packs, hdr):
    """Compile each fork in isolation with this checkout's actual DXC rules."""
    for name, files in packs.items():
        base = root / name
        manifest = base / "apps" / "larp"
        manifest.mkdir(parents=True)
        source = base / "shaders" / "replace"
        source.mkdir(parents=True)
        for member, data in files.items():
            if member.endswith((".hlsl", ".hlsli", ".h", ".interface", ".views")):
                (source / member).write_bytes(data)
        shutil.copytree(hdr, base / "shaders" / "replace-hdr")
        driver = base / ("build-pack.exe" if os.name == "nt" else "build-pack")
        env = dict(os.environ, CARGO_MANIFEST_DIR=str(manifest.resolve()),
                   LARP_SHADERS_DIR=str(source.parent.resolve()))
        log = base / "build.log"
        with log.open("wb") as stream:
            for cmd in (["rustc", "--edition=2024", "apps/larp/build.rs", "-o", str(driver.resolve())],
                        [str(driver.resolve())]):
                run = subprocess.run(cmd, cwd=ROOT, env=env, stdout=stream, stderr=subprocess.STDOUT)
                if run.returncode:
                    raise SystemExit(f"{name} shader build failed. See {log}")
        built = base / "target" / "shader-replace"
        for file in source.glob("*.hlsl"):
            if not (built / file.with_suffix(".dxil").name).is_file():
                raise SystemExit(f"Missing compiled shader for {name}/{file.name}")
        (built / "complete.txt").write_text(SOURCES[name] + "\n", encoding="ascii")
        print(name, len(list(source.glob("*.hlsl"))), "programs", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="New directory for LARP_SHADERS_DIR")
    parser.add_argument("--hdr", type=Path, default=ROOT.parent / "larp-shaders/replace-hdr")
    parser.add_argument("--variants", action="store_true",
                        help="Compile complete, separate fork packs with matched metadata and headers")
    args = parser.parse_args()
    if not args.hdr.is_dir():
        parser.error("Provide the original ScaryMerge replace-hdr folder with --hdr")
    packs = {name: sources(revision) for name, revision in SOURCES.items()}
    args.output.mkdir()
    if args.variants:
        compile_variants(args.output, packs, args.hdr)
        return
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
