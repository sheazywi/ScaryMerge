# ScaryMerge

An unofficial merge of [LarpCity](https://github.com/larpcity/larp) with selected work from its
forks, in one build. It is a compatibility layer that runs an Xbox Series title natively on
Windows from files you supply.

**This repository contains no game files, code or assets.** You need your own copy of the game.
It is not affiliated with or endorsed by the game's developer or publisher, and it is not an
official build of LarpCity or of any fork listed below. Please do not report problems with this
build to them; open an issue here instead.

## Status

| | |
|---|---|
| Base | LarpCity `main` at `89090d5f` |
| Release build and diagnostics build | compile |
| Automated tests | 3,394 pass; 2 are skipped (they need the `loom` crate) |
| Tested hardware | one PC, NVIDIA (see [Benchmarks](#benchmarks)). Not tested on AMD, Intel or Linux |
| Play testing | very little: minutes in the opening scene and its surroundings, at 1920x1080 |

## What is in it

| Project | Revision | What comes from it |
|---|---|---|
| [LarpCity](https://github.com/larpcity/larp) | `89090d5f` | The base: the emulator, the F10 menu, keyboard and mouse |
| [DropItLikeItsHot (DILIH)](https://github.com/RicerBoy/DropItLikeItsHot) | 1.4.1 | Paged descriptor views, DLSS Ray Reconstruction, HDR tone mapping, first person, DirectStorage and CPU savers, render-phase scheduler |
| [VODKA](https://github.com/skuza-oss/vodka) | `b4193766`, `389813d8` | Frame Warp and Intel XeSS frame generation (both experimental), native DLAA, streaming blocks, shader fixes |
| [Darner](https://git.gtahub.st/TrustNo1/Darner) | `c956dc34` | Water tile readiness, lane pairs, worker selection |
| [GimzzyLarp](https://git.gtahub.st/gimzzy/GimzzyLarp) | `f2502200` (4.8) | Lighting, reflection and vignette fixes, video memory fixes |
| Golden Hour | 0.5.0 | Shadow, camera-turn and display-scaling fixes it had collected |
| [VI-Ultrawide](https://github.com/outcome/VI-Ultrawide) | `a72b841e` | Optional ultrawide plug-in |
| [OceanDrive](https://oceanport.site/SpaYco/OceanDrive) | `def49848` | Metadata cache, extra shaders |

Where LarpCity and a fork do the same thing, LarpCity's version is kept.

## What is new in this release

Changes over the previous merged build.

**LarpCity moved forward** to `89090d5f`, with its own copy slabs, heaps, pipeline cache,
input handling, weather fix and frame pacing replacing several older ScaryMerge switches.

**Newly taken from the forks**, on by default:

| Change | From | Turn off with |
|---|---|---|
| Recording threads start the heaviest render phases first | DILIH 1.4 | `LARP_SUBRENDER_LPT=0` |
| A render phase that becomes ready may jump the queue | DILIH 1.4.1 | `LARP_LPT_DYNAMIC_POP=0` |
| `larp precompile` limits its threads by installed memory | DILIH 1.4 | `LARP_PRECOMPILE_MEMORY_CAP=0` |
| Multiply-adds split, against blocky shadows on NVIDIA | DILIH 1.4 | `LARP_FMA_SPLIT=0` |
| No limit on motion vectors in fast camera turns (less ghosting) | Golden Hour | `LARP_TURN_LIMIT=1` |
| Sharp picture with Windows display scaling | GimzzyLarp | `LARP_DPI_AWARE=0` |

Off by default, because black textures were seen once in testing and the cause is not known yet:
separate video memory heaps for medium textures (`LARP_TEX_MEDIUM_KB=2048`) and dropping kept
textures when video memory is over budget (`LARP_KEPT_OVER_DROP=1`), both from GimzzyLarp.

Always on: a shader branch fix for lost sunlight on AMD (VODKA), cube map detail level, plain
point sampling and two shadow shader fixes (GimzzyLarp), and an off switch for copy slabs
(`LARP_COPY_SLAB=0`, VODKA).

**Fixed: a washed-out right and lower part of the picture**, which the previous merged build had
too. Five of VODKA's vertex shaders draw the lighting tiles in a way that needs a change to the
program that this merge does not have; the pack no longer includes them.

**Fixed while merging:** the view table queued entries twice, DLSS Ray Reconstruction could not
be selected, and Exit Game, XeSS frame generation, Frame Warp's menu row, shader packs and
several other features had lost their wiring.

**The ScaryMerge setup.** [config/scarymerge](config/scarymerge) holds every option this merge
adds, with the improvements turned on: full-resolution DLAA, 16x anisotropic filtering, the
game's second temporal blur bypassed, faster unpacking while streaming, and no lens flare or aim
vignette. Start the game once, close it, then run:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File config\scarymerge\apply.ps1 -Data "<your data folder>"
```

It keeps a `.before-scarymerge` copy of your files. Full-resolution drawing costs frame rate; set
`upscaler_mode = quality` in `settings.ini` if you want it back. Files with every value at its
default are in [docs](docs): [menu options](docs/scarymerge-menu_style.example.ini),
[settings.ini lines](docs/scarymerge-settings.example.ini).

The first start after updating compiles every shader again. It takes several minutes and the
game takes no input while it does.

## Benchmarks

Opening scene, 1920x1080 output, DLSS performance (960x544 drawn), frame generation off, Reflex on,
60 fps cap, shaders warmed, three runs of each build, taken in turn:

| Build | Median frame rate, each run | Frame time |
|---|---|---|
| Previous merge (Dec 12), with the same five shaders removed | 28.8, 28.7, 28.9 fps | 34.6 to 34.8 ms |
| This release | 36.7, 33.4, 35.7 fps | 27.3 to 29.9 ms |

Read it as roughly a fifth to a quarter faster in this one scene, not as a promise: the runs were
not perfectly still (some had controller input), and the card was only 58 to 78 % busy, so the
processor was the limit. Plain LarpCity is not in the table because the scripted runs never got
it into the game. These figures are at DLSS performance, not the setup above, which draws four
times as many pixels and is slower.

| Test PC | |
|---|---|
| Processor | AMD Ryzen 7 5800X (8 cores, 16 threads) |
| Memory | 64 GB DDR4-3200 |
| Graphics card | NVIDIA GeForce RTX 4070 Ti, 12 GB, driver 621.47 |
| System | Windows 11 Pro (build 26300), High performance power plan, NVMe SSDs |
| Picture | 1920x1080 output |

## Known problems

- Dark patches on some surfaces, and once a character's clothes drawn solid black. Not explained.
- The game stops for a few seconds, at worst over ten, when it compiles a shader it has not seen.

## Not included

- DLSS 5 neural rendering (VODKA's experimental version; by its own account RTX 50 only).
- DILIH's newer translator and barrier work, its launcher, themes and save manager.
- GimzzyLarp's DLSS exposure diagnostics, site tables, DualSense changes and updater.
- Golden Hour's HDR plane fixes, 40 fps pacing, keyboard layer and all binaries.

[MERGE-NOTES.md](MERGE-NOTES.md) lists each item and why.

## Build

Windows 10 or 11 x64, [rustup](https://rustup.rs) (the toolchain is pinned in
`rust-toolchain.toml`), Visual Studio 2022 C++ Build Tools and the Windows SDK (`dxc.exe`).

The replacement shader sources are not in the tree. The history holds LarpCity's, which is the
simplest set to build with:

```powershell
git clone https://github.com/sheazywi/ScaryMerge.git
```

```powershell
cd ScaryMerge
```

```powershell
git restore --source=89090d5f --worktree -- shaders
```

```powershell
cargo build --release -p larp
```

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\get-runtime.ps1
```

```powershell
.\target\release\larp.exe run "C:\path\to\game_scarlett_master.exe" --execute --console series-x
```

`get-runtime.ps1` downloads the redistributable runtime files (Agility SDK, DLSS, FSR, SDL3)
from their vendors. To build the combined shader pack that also carries the forks'
replacements, fetch each revision listed in `scripts/scary-shaders.py` from its project, run
the script and point `LARP_SHADERS_DIR` at its output.

Settings are in the F10 menu. Every switch is listed in
[docs/environment-variables.md](docs/environment-variables.md). For setup, controls and
troubleshooting, the guides in [docs/](docs) are LarpCity's and describe its release packages.

## Credits and licence

GPL-3.0-or-later ([LICENSE](LICENSE)). This merge is other people's work put together: VIctory
by Marvisak and contributors, larp by CNF, LarpCity and its contributors, and the authors of
the projects in the table above and of the ports they themselves credit. See
[CREDITS.md](CREDITS.md).
