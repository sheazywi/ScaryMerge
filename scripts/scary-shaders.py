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
    "larp": "89090d5fbaa1ee94d557f0aa6e018e340ced76d2",
    "vodka": "b41937665944205050d39aca516887a53b2796c9",
    "darner": "c956dc345a9323b2cdf6d6a23737451b48a2eb9c",
    "ocean": "def498481da865f02798b0f9613e3272deb5dbab",
    "gim": "017346815ce015fb85a520ad215ef08f65b1b766",
}


# Fixes to larpcity's replacements that another fork found, applied to the
# assembled pack: (file, old, new, times it must be found).
FIXES = [
    # A lane that discards the read went past the array; the console's index is
    # zero there (GimzzyLarp b64ac7ad, from Legend).
    ("4e816e1ef600ddcf.compute.hlsl",
     "_65[(_190 ? 0u : _6333) >> 2u];", "_65[0u];", 1),
    # Two raw loads missed the view's byte offset (the same commit).
    ("559d9f0184e15fe3.compute.hlsl",
     "heap_srv_raw(_1783).Load<uint>((min(((_525 * 48u) + 12u), 2147483584u) >> 2u) * 4 + 0)",
     "heap_srv_raw(_1783).Load<uint>(shifted(_1783, (min(((_525 * 48u) + 12u), 2147483584u) >> 2u) * 4 + 0))", 1),
    ("559d9f0184e15fe3.compute.hlsl",
     "heap_srv_raw(_5138).Load<uint>((min(WaveReadLaneFirst(_5109), 2147483584u) >> 2u) * 4 + 0)",
     "heap_srv_raw(_5138).Load<uint>(shifted(_5138, (min(WaveReadLaneFirst(_5109), 2147483584u) >> 2u) * 4 + 0))", 1),
]


# Replacements that must not go in a pack without a change to the program.
# VODKA's zero-GS tile vertex shaders write six corners a tile and need the
# layer to leave the rectangle geometry stage out and to draw six vertices for
# each three the title asks for. This tree does neither, so with them only a
# part of the screen's lighting tiles is drawn (seen 2026-12-14: the right and
# lower part of the picture washed out).
NEEDS_PROGRAM_SUPPORT = tuple(
    f"{name}.vertex.hlsl"
    for name in (
        "1d7b30217b395cd8",
        "23f70fe3863757dc",
        "25ebc92075b62822",
        "72c739b61097456d",
        "e732a8b4bea4c0dd",
    )
)


def apply_fixes(out):
    for name, old, new, times in FIXES:
        path = out / name
        data = path.read_bytes()
        found = data.count(old.encode())
        if found != times:
            raise SystemExit(f"{name}: a fix expected {times} place(s), found {found}")
        path.write_bytes(data.replace(old.encode(), new.encode()))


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
        if hdr.is_dir():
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
    parser.add_argument("--hdr", type=Path, default=ROOT.parent / "larp-shaders/replace-hdr",
                        help="Optional folder of HDR tone mapping replacements; left out when it is not there")
    parser.add_argument("--variants", action="store_true",
                        help="Compile complete, separate fork packs with matched metadata and headers")
    args = parser.parse_args()
    packs = {
        name: {file: data for file, data in sources(revision).items() if file not in NEEDS_PROGRAM_SUPPORT}
        for name, revision in SOURCES.items()
    }
    args.output.mkdir()
    if args.variants:
        compile_variants(args.output, packs, args.hdr)
        return
    out = args.output / "replace"
    out.mkdir()
    if args.hdr.is_dir():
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
    apply_fixes(out)


if __name__ == "__main__":
    main()
