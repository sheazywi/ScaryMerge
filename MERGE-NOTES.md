# ScaryMerge integration history

This repository is the combination of two builds:

| Source | What it is | Where it lives |
|---|---|---|
| larp-main | Upstream `larpcity/larp` at `eb85fe3` (the first merge; newer ones below) | branch `main` (remote `larp-upstream`) |
| larp-dilih | "DropItLikeItsHot" 1.2.3 zip, overlaid on upstream base `459db13` | branch `dilih` (commit `8183ac8`) |
| merged | 3-way merge of the two, base `459db13` | branch `merged` (this one) |

The older base `459db13` was used on purpose. The DILIH snapshot predates some upstream work, so
merging against a newer base would have silently deleted upstream changes.

Policy chosen by the owner: **larp-main wins wherever both builds implement the same feature.
DILIH-only extras are ported on top.** Only the owner's private repository (`origin`) is pushed
to; both upstream push URLs are disabled.

## Fifth re-merge (2026-12-14): larpcity 89090d5f

`larp-upstream/main` at `89090d5f` merged into the F10 build (`19ae6ff1`). larpcity wins
wherever both do the same thing. Tests: 3,394 pass with the shader pack built from this merge and the ports below;
two larp-gpu tests that use `loom` were skipped (the crate was not downloaded). The default
and diagnostics builds compile. The build has been started as far as its menu; it has not been
played.

**Taken from larpcity instead of ScaryMerge's own version** (the switch no longer exists):

| Switch | Was | larpcity has |
|---|---|---|
| `LARP_FIRST_PERSON_FOV` | first-person FOV | its FOV rows (on foot, first person) |
| `LARP_SEND_AS_PREPARED(_PARTS)`, `LARP_SUBMIT_SPLIT` | split submissions | prepared groups, always |
| `LARP_HEAP_AHEAD*`, `LARP_HEAPFEED_SHARDS` | heap feed options | its heaps and feed |
| `LARP_COPY_SLABS*`, `LARP_ONE_MAKER` | copy slabs (**were on by default**) | `ownedslab` |
| `LARP_BUFFER_AHEAD*` | buffer copies ahead (off) | nothing |
| `LARP_FILLED_LEVELS` | finer texture levels (off) | its texture events |
| `LARP_BATCH_TRANSITIONS` | batched barriers | nothing |
| `LARP_BARRIER_DEDUP` | duplicate global barriers once | merges them always |
| `LARP_REFUSE_PIPELINES` | test switch and the conservative retry of a refused pipeline | its pipeline code |
| `LARP_WARM_ROOT_SKIP` | warm start without root signatures (off) | no place for it now |
| `LARP_HOST_MIN_WAVE` | test switch | nothing |
| `LARP_RT_SANITIZE` | ray tracing guards (off) | the guards, always on |
| `LARP_MINMAX_NONZERO`, `LARP_LEGACY_NEUTRAL`, `LARP_LEGACY_FINITE` | maths shortcuts (off) | its own proofs |
| `LARP_ALIAS_RESIDENCY` | alias pool priority | `LARP_RESIDENCY_ALIAS_POOL`, on |
| `LARP_METER_TEST_ALONE` | test only | nothing |

Also larpcity's now: the weather fix (default **on** here, as ScaryMerge's was), alt-enter and
window close handling, the pipeline blob folders (older builds' cached pipelines are **not**
adopted: the first start compiles again), tiled water shader `1aa247ed3653b616` (its own
replacement), BVH builder fences, the half-float wave sum where not every lane runs.

**Changed for saved settings:** ScaryMerge's tone mapper peak moved from the key
`hdr_peak_nits` to `hdr_tonemap_peak`; `hdr_peak_nits` is now larpcity's "display peak told to
the game". A file with the old value `display` under `hdr_peak_nits` gets a warning.
`scaling_mode` is larpcity's again (the same text values, such as `2/3`).

**Fixed while merging** (the text merge had dropped or mixed these): the view table queued
every entry twice; larpcity #3237 (second chance) and #6491 (release outside the lock) ported
into the paged table; DLSS Ray Reconstruction could not be selected; native DLAA, XeSS frame
generation (swap chain and present), Frame Warp's menu row and first-person signal, Exit Game,
shader packs, game TAA bypass, card reserve, copy scatter, first draw, warm-over, write-combined
page reuse, DirectStorage direct hits, record-side thread sorting, bulk core pools, picture
switches (`LARP_NO_VIGNETTE` and others), `LARP_F16_NATIVE`, `LARP_BARRIER_UAV` and the open
loops of the tiled shadow programs had lost their wiring.

**Exit Game** first failed to install at start: larpcity's shared script-event hook already held
the slot. It now registers with that hook.

**Staged shader packs** (`run/shader-packs`, `LARP_SHADER_PACK`) were built from the previous
pins and are older than this code. The default folder is not affected.

**Washed-out picture (fixed 2026-12-14):** with the merged pack, only part of the screen's
lighting tiles was drawn and the right and lower parts of the picture washed out. It was there
in the Dec 12 build too. Cause: VODKA's zero-GS tile vertex shaders (`1d7b30217b395cd8`,
`23f70fe3863757dc`, `25ebc92075b62822`, `72c739b61097456d`, `e732a8b4bea4c0dd`) need VODKA's
change to the program (no rectangle geometry stage, six vertices for each three), which this
tree does not have. `scripts/scary-shaders.py` now leaves them out. Found by running the game
with halves of the pack removed; plain larpcity's replacements were clean from the first run.

**Asset policy:** larpcity's `.nix`, `.cjs`, `.envrc` and example env files are allowed.
`crates/larp-hle/src/keymap_context_actions.tsv` and `keymap_ui_menu_contexts.tsv` are
exceptions by path: they look game-derived, larpcity tracks them and its code includes them,
and **the owner has not decided** whether to keep them. `host.rs` and `lower.rs` are over the
size limit, as in larpcity's tree.

### Ported from the other forks (2026-12-14, second pass)

Only self-contained pieces that fit larpcity's code. **None of this has been played**,
and the defaults were tested on each fork's own base, not on larpcity `89090d5f`.

| From | What | Default, how to turn off |
|---|---|---|
| DILIH 1.4 | recording threads take the heaviest render phases first | on; `LARP_SUBRENDER_LPT=0` |
| DILIH 1.4.1 | ready phases may also jump the queue | on; `LARP_LPT_DYNAMIC_POP=0` |
| DILIH 1.4 | `precompile` thread cap by installed memory | on; `LARP_PRECOMPILE_MEMORY_CAP=0` |
| VODKA | branch on the plain condition (AMD lost sunlight) | always |
| VODKA | copy slab off switch | `LARP_COPY_SLAB=0` turns slabs off |
| GimzzyLarp 4.8 | cube map least level under a sharpness bias; one-tap point sampling | always |
| GimzzyLarp 4.8 | two shadow shader fixes in larpcity's replacements (applied by `scripts/scary-shaders.py`) | always |
| GimzzyLarp 4.8 | medium textures in their own video memory heaps | off since 2026-12-14 (black textures, unexplained); `LARP_TEX_MEDIUM_KB=2048` |
| GimzzyLarp 4.8 | kept mip levels dropped over the memory target | off since 2026-12-14 (black textures, unexplained); `LARP_KEPT_OVER_DROP=1` |
| Golden Hour 0.5.0 (bandaid fork, DILIH 1.4) | fused multiply-adds split (NVIDIA shadow blocks) | on; `LARP_FMA_SPLIT=0` |
| Golden Hour (SAS) | no limit on motion vectors in fast camera turns | on; `LARP_TURN_LIMIT=1` keeps the limit |
| Golden Hour (GimzzyLarp) | Per-Monitor V2 DPI awareness | on; `LARP_DPI_AWARE=0` |

The shader translator changed, so the first start translates every shader again.

**Not ported:**

- DILIH 1.4/1.4.1 translator passes (`LARP_SMEM_VEC`, `LARP_EXCHANGE_OPT`, `LARP_LDS_ONE_HALF`,
  `LARP_SHADER_D2`) sit on DILIH's split translator, not on larpcity's `lower.rs`. Its barrier and
  ray-tracing changes (`LARP_DEEP_BARRIERS`, `LARP_RT_PARALLEL_BUILDS`, `LARP_NARROW_INDIRECT`,
  `LARP_WDDM_BATCH`, `LARP_RT_LEAN`, `LARP_RT_POST_BUILD_SYNC`) and pipeline give-back
  (`LARP_PIPELINES_REASK` / `_CAP`) sit on code larpcity has rewritten. Its keyboard and mouse
  stack, launcher, themes and save manager were left out as before; its keyboard fixes (#378,
  #365, #380) were not checked against larpcity's controls.
- DILIH 1.4.1's default-on VODKA set (`LARP_FAST_FP`, `LARP_VODKA_PASSES`, `LARP_MESH_EXACT`,
  `LARP_VODKA_SHADERS`) and its change that turns loop exit and join edges on for every card:
  they belong to its translator. Loop exit and join edges stay as larpcity has them.
- Already in larpcity: the wait budget of the newest frame, the 64-bit vertex range check, the
  larger alias pool, the Radeon tile flags, the glass prepass skip on AMD.
- VODKA 0.7.2-dev's large bundle, adaptive mip limit, sidecar check for its own updater.
- GimzzyLarp: DLSS exposure (diagnostics builds only), hair strand root SRV (not tried by them),
  site tables, DualSense support, processor patches, launcher and component updater.
- Golden Hour: HDR plane order and interface edges (larpcity's HDR code differs, no HDR screen to
  test), 40 fps pacing and Reflex cap (larpcity's pacing), SAS keyboard layer, truekeys, VISE and
  every binary.

## ScaryMerge F10 build (2026-12-12)

This is a selective source integration into the existing merged branch. The local
refs under `refs/scary/` pin the inspected heads. The table lists the ports.

| Source | Revision | Changes |
|---|---|---|
| [LARP](https://github.com/larpcity/larp) | a0e6829d | Core and PE updates, BCpack, loader fixes, input prompts, shader caching and 16-bit shader compilation |
| [DropItLikeItsHot](https://github.com/RicerBoy/DropItLikeItsHot) | 5e3f1999 | Paged descriptor views, bitsets, spare page reclamation, native temporal render scaling and optional 16x anisotropy |
| [VODKA](https://github.com/skuza-oss/vodka) | b4193766 | Experimental Frame Warp, Intel XeSS FG, native DLAA, tile scaling, CPU fence path, streaming texture blocks and shaders |
| [Darner](https://git.gtahub.st/TrustNo1/Darner) | c956dc34 | Water tile readiness, lane pairs and automatic subrender worker selection |
| [VI-Ultrawide](https://github.com/outcome/VI-Ultrawide) | a72b841e | Optional DXGI plug-in with F10 activation and settings. Legacy automatic EXE restoration removed |
| [OceanDrive](https://oceanport.site/SpaYco/OceanDrive) | def49848 | Metadata cache, PIX labels and additional shaders |
| [GimzzyLarp](https://git.gtahub.st/gimzzy/GimzzyLarp) | 01734681 | GI, reflections, vignette, flare, hair shadows and buffer view slack |

### Experimental Reflex build

Use `run/play-reflex.bat` for this build. It shares the normal game saves and
settings, uses a separate executable and writes `logs/reflex-last.log`.
Its default replacement shaders come from the installed original pack. This
choice follows a 720p test where the combined replacements showed a visible
horizontal break and the original pack produced clean captures. The specific
shader responsible has not been isolated. The later temporal scale correction
and VR behavior have not been verified in gameplay.

In F10, open Frames and find Reflex 2 Frame Warp under Latency. It starts off.
The experimental implementation adapts VODKA's NGX integration. A compatible
NVIDIA GPU, a working NGX runtime including `nvngx_latewarp.dll`, and external
upscaling with camera and depth inputs are necessary. Runtime files are not
included. The DLL can be placed in the launcher's dlss directory or discovered
through `LARP_LATEWARP_PATH` before startup. Missing dependencies leave the
original presentation path intact.

* **On** uses late camera motion without frame generation.
* **Experimental FG** also tries post-generation correction on the direct
  DLSS-G path. It estimates intermediate camera and input samples, preserves
  depth for the paced frames and composites separate HUD planes afterwards.
  Streamline, unsupported generators, missing separate planes or a stretched
  output skip the combined path. Generated frames use an approximation of
  depth from the latest rendered frame. Artifacts and latency are unmeasured.
* **Off** keeps Frame Warp disabled. Standard Reflex remains available.

[NVIDIA's compatibility statement](https://www.nvidia.com/en-us/geforce/news/reflex-2-frame-warp-available-now-in-the-finals/)
excludes DLSS Frame Generation. The [ReShade reference](https://github.com/chasmlol/reflex2-framewarp-reshade)
uses custom camera and HUD integration for a different game. The ScaryMerge
experimental path is unverified on hardware with the runtime installed.

### Intel XeSS Frame Generation

F10 > Frames > Latency offers a separate VODKA XeSS FG mode. Restart to
select the Intel swap chain. Set LARP_XESS_PATH to a directory containing
libxess_fg.dll and libxell.dll. Use DLSS or FSR upscaling with a full-size
output. While selected, XeSS FG takes priority over Streamline, the built-in
generators and Frame Warp. If unavailable, the build presents real frames.
Intel XeLL takes over latency control when the Intel swap chain is active.
This backend has not been tested in gameplay.

### Replacement shader variants

After building the regular release, compile the five alternative packs with
`python scripts/scary-shaders.py ../scary-variants --variants` then run
`./scripts/stage-reflex.ps1` with the existing play-scary.bat and bin folders.
The script needs fresh destination names. Select a shader pack in Performance
and restart. The two other sources supply no independent replacement set.
Each pack retains its own headers, shader programs and binding files. The
original combined pack remains selectable. Each change can require compilation.

The alternative packs cover HLSL replacements only. Rust translators, launcher
front ends, vendor backends and fork-specific engine subsystems that target
incompatible APIs are still only partially integrated. The checkout retains
ScaryMerge's own launcher and translation pipeline.

### Using F10

Start `run/play-scary.bat`. The launcher shares the Steam profile and saves in
`run/data`, uses `run/cache-scary` and writes `run/logs/scary-last.log`.
Keep using the existing VR launcher for VR. The fullscreen menu is the default
unless the profile explicitly chose classic. New controls use English text in
all locales. The eight new tabs contain 68 options. Environment settings from a
launcher take priority. Restart after changing startup options.

Ultrawide adjustments default to off. To use automatic sizing, select Default
for Display resolution, enable VI-Ultrawide under Ultrawide and restart.
The nine plug-in choices live separately in `bin-scary/uw-options.ini`.
Keep this file when moving builds or exporting a profile.

### Building from this checkout in PowerShell

The combined shader source pack is outside Git. To recreate it in a fresh directory,
run `python scripts/scary-shaders.py ../larp-shaders-combined` with the pinned
objects and the existing sibling larp-shaders/replace-hdr directory available.
The pack's sources.txt records which fork supplied each program.

```powershell
$env:LARP_SHADERS_DIR = (Resolve-Path ../larp-shaders-combined).Path
$env:CARGO_TARGET_DIR = Join-Path (Split-Path (Get-Location).Path) '_target'
cargo build --release --locked -p larp
Push-Location optional/ultrawide
cargo build --release --locked
Pop-Location
.\scripts\stage-scary.ps1 -Game 'C:\path\to\game_scarlett_master.exe'
```

Staging uses the installed runtime dependencies in `run/bin` and requires fresh
destination names to protect existing files.

### Native60 performance profile

After staging the regular build, run `.\scripts\stage-native60.ps1` once.
Launch `run/play-native60.bat`. This uses the Series S profile, a 1280×720
output with 1:1 render scale, no frame generation and reduced lighting, LOD,
water and shadow settings. Some advanced title settings are experimental.
The profile enables supported variable rate shading and keeps world-load
pipelines when memory permits. It omits the optional Ultrawide proxy.

The launcher shares game saves and the ScaryMerge cache. F10 changes are
kept in `data/7952987A/native60` separately from the regular settings.
A 60 FPS cap is a target. Only assess performance in gameplay after compilation.

## Fourth re-merge (2026-12-09)

| Upstream | Up to |
|---|---|
| `larpcity/larp` main, merged | `f2f86d22` (v1.3.0 and 88 commits after `9b3d8db9`) |
| DILIH `main` | nothing new: `6b9db2a4` is the 1.2.4.2 source already taken (`4fa2efdc`) |
| DILIH `playtest` | **not taken**: 1.3 playtest RC2 (`dfc3ca04`), a release candidate "not final"; 57,000 lines changed, among them a split of the translator (`lower/valu.rs`, `perm.rs`, ...) that cannot sit on larpcity's `lower.rs` |

Where larpcity landed what the merged tree had taken from DILIH, larpcity's copy is kept:

- NVIDIA user-data row (#2811): larpcity's `set_host_nvidia` replaces the port; `LARP_NV_USER_ZERO` and
  its `user_zero_tests.rs` are gone. (`LARP_HOST_MIN_WAVE` stays with it: `set_host_min_wave`.)
- 16-bit interpolation into the high half (#4584): larpcity's lowering. `LARP_INTERP_HIGH_HALF=report`
  still counts.
- Tiled shadow programs (#432): lane pairs on 32-lane hosts, from larpcity's `whole.rs` and
  `stripped_gone.rs`. DILIH's `LOOPS_OPEN` list stays, but no longer touches those programs; the two
  `WaveWide` entries of ours (deferred lighting, local shadow trace) stay.
- Heap free lists (`Free`): the `LARP_HEAP_AHEAD` code (DILIH) now runs on larpcity's `Free` type.
- Fence spin (`WaitOnAddress`, #4477): larpcity's hook and DILIH's tint fix are both installed.
- `levers::minmax_skips` (`LARP_MINMAX_NONZERO`) joins larpcity's `LARP_HOST_FLOAT` test; both off by default.

Dropped with the merge: the present-time back buffer transition tests (`present_back_end_transitions`
is not in this tree: its present path is the older one, as before this merge); our
`stripped_gone_programs_have_no_whole_rule` test (larpcity has both rules on purpose).
Four more `host.rs` test modules are files under `host/` to stay under the size limit.

**Grizzly** (a fork of CNF's larp) was asked about and is **not merged**: no public repository was found.

## Third re-merge (2026-12-08)

| Upstream | Up to |
|---|---|
| `larpcity/larp` main, merged | `9b3d8db9` (v1.2.5, v1.2.6-rc.1 and 15 commits after it) |
| DILIH `release/1.2.4.2-source`, picked | from `92714ee5..4fa2efdc`, listed below |

larpcity reverted `LARP_HOST_FLOAT` (#484, #3059) for v1.2.5; the revert is followed.

**Picked from DILIH**

| Commit | What |
|---|---|
| `21955d0f` | DirectStorage wakes all workers by default again (`LARP_DSTORAGE_WAKE=one` opts in); DILIH saw a start stuck at loading with one |
| `7a9b6da6`, `0d6d673f` | NVIDIA black or flickering objects (larpcity #2811, not in larpcity's main). Changes shader translation; `LARP_NV_USER_ZERO=0` turns it off |
| `6dc5be08` | XStore: the missing offline store result calls |
| `e66cdba2` | Video memory growth: fewer empty heaps kept when the card is full, memory watch lines. The kept-texture cap stays larpcity's, which already applies to every card |
| `3524a965` | Grey stand-in instead of zeros for textures still waiting (bright green surfaces) |
| `9aef7ab7` | Black phone photos |

**Skipped:** the keyboard and mouse series, the DualSense and DualShock 4 series, the launcher
changes (sidebar, carry-over, MFG button, card picker, Screen gradient hold `589495e2`), the offline
shader preparing window, FSR frame generation on every NVIDIA card (`b5460521`), the Skodar frame
count (`2fc77d85`), `c1849fdc` (DILIH's narrow barriers were never taken), the picture A/B switches
(`94cc9145`) and water clear on by default (`5d6c2dbd`), the version and documentation commits.
For the next DILIH merge, only commits after `4fa2efdc` are new.

**Changed here:** the F9 / FPS panel in the top left corner starts 8% of the screen height lower
(`overlay/panels.rs`, `TOP_LEFT_DROP`), clear of the title's health, stamina and focus. The other
corners are as before. Four more `host.rs` test modules are files under `host/`, to stay under the
policy's size limit.

Tests: 1354 passed, 1 failed: `cpusample`'s `busy_threads_are_found_while_others_allocate`, which
passes when run alone. Not run in the game when this was written.

## Restored DILIH features (2026-12-07, evening)

Asked for by the owner. From DILIH `next/1.2.4` (`92714ee5`), wired into larpcity's code.

| Feature | How it is turned on | Out of the box |
|---|---|---|
| Culling guard: a culling pipeline is waited for, never skipped | always | on |
| Second driver cache trim at start | always | on |
| Refused-pipeline safety net (conservative retry, indirect guard) | always; `LARP_REFUSE_PIPELINES` to test | on |
| Alt+Enter flicker fix | always (the launcher posts the new bit too) | on |
| Exit Game | `exit_game` (F10) or `LARP_EXIT_GAME=1` | off |
| First-person field of view and key | F10 Controls > Camera; `LARP_FIRST_PERSON_KEY` | the game's view |
| DirectStorage: cache hits read straight in | `LARP_DSTORAGE_HIT_DIRECT=0` turns it off | on |
| DirectStorage: same data not read twice | `LARP_DSTORAGE_SAME=1` | off |
| Faster inflate | `LARP_INFLATE=fast` | off |
| Heap feed in lanes | `LARP_HEAPFEED_SHARDS=2..16` | off |
| DILIH shader warm-up (compute and previously drawn) | `LARP_WARM=all` warms everything, as larpcity does | **on: default changed** |
| DLSS Ray Reconstruction | upscaler `dlss-rr` (4); `LARP_DLSS_RR_PRESET`; needs `nvngx_dlssd.dll` | not selected |
| HDR tone mapping | `LARP_HDR=1` **and** a tone mapper (`hdr_tonemap` / `LARP_HDR_TONEMAP`) chosen before the start | off |

- The culling guard matters only with `LARP_SKIP_PIPELINES`, `LARP_PIPELINE_WAIT_MS` or another
  title build: on this build the layer already waits for every pipeline.
- Unavailable Ray Reconstruction falls back to DLSS, then FSR.

**HDR tone mapping shaders** are 13 files in `<workspace>\larp-shaders\replace-hdr`
(untracked, like the others): the 12 final composites (`postfx.rs` lists their hashes) and the PQ
output `6c948c6e56430fb7`, from sov87/hdr-larp `src/hdr_shaders`. The only edit is that the view
heap literals are the macros of `view_heap_layout.hlsli`. sov87's HUD shader is not used.
Differences from DILIH:

- 20 layer constants, not 16 (sov87's current shaders); the four new ones stay 0.
- The heap view slot follows the heap's real size.
- `run.rs` reads `hdr_tonemap` from `settings.ini` before the shaders are read. DILIH reads the
  shaders first, so a choice made in the menu never took effect there.
- The 12 composite pipelines built on the owner's card with the HDR shaders. The PQ output
  pipeline was not built (it is not in the owner's pipeline list), and the picture has not been
  seen on an HDR display.
- `hdr_vignette` is 0 by default (hdr-larp's reference): tone mapping removes the vignette.

Tests: 1272 passed, 1 failed on the final run:
`cpusample::tests::busy_threads_are_found_while_others_allocate`, a timing test that passed three
times when run alone (the game was running during the full run). Nothing restored here has been
run in the game. The new translations are machine-written and unreviewed.

## Second re-merge (2026-12-07, afternoon)

Taken in, in this order:

| Upstream | Up to |
|---|---|
| `larpcity/larp` main | `ec5e99e4` |
| `larpcity/larp` `release/v1.2.4` | `00af3db5` (holds pull requests main does not have yet; they may arrive again through main) |
| DILIH `next/1.2.4`, merged | `9ec0a3ae` (memory watch, heap ahead on, the sov87 weather fix) |
| DILIH `next/1.2.4`, picked | from `9ec0a3ae..92714ee5`: DirectStorage oldest batch first, photo mode saves, `LARP_BIND_FAST` (off), the launcher's game-folder check |

The weather fix's menu row and its strings are gone with DILIH's old version of it;
`LARP_WEATHER_FIX=0` still turns the fix off.

Already covered by larpcity's own code, so DILIH's version was left out: the 12 GB texture cap,
the ray-tracing read lock and positions pass, narrow RT barriers, key taps, dark title bar,
zip-logs, the memory-speed warning, no cursor with a pad, Alt+Enter. (Alt+Enter was not in fact
covered: DILIH's flicker fix was missing until it was restored, above.)

**Not ported** (new in DILIH, would need wiring into larpcity's menu, input or window code):
any resolution, safe-settings guard, monitor choice, frame cap and pacing, video memory limit,
owned add-ons, the new keyboard and mouse keymap, two stuck-mouse fixes (larpcity pull requests
#1889, #1890), button prompts that follow the last input, `LARP_DLSS_REUSE`, the MFG unlock
(larpcity has its own), CPU usage on the performance panel, the DILIH icon.

For the next DILIH merge the base **stays** the local tag `dilih-124-merged` (`9ec0a3ae`): only
four commits of `9ec0a3ae..92714ee5` were picked, so the rest must show up again.

Also changed:

- The overlay (F10 menu, panels) is recorded with the back buffer as a copy destination again;
  the first merge left it a render target.
- `host.rs` was over the asset policy's size limit: its larger test modules are now files under
  `host/`. An upstream CI script the policy does not allow was removed with its step. The policy
  itself is unchanged. Both will conflict whenever larpcity edits those tests or that script;
  raising `MAX_FILE_SIZE` and allowing `.cjs` instead is the owner's call.
- The VR work moved out of this repository, to `a separate VR repository` (`integrations\larp\`). It is
  still based on `cb1384bd`, the build before this re-merge.
- Tests: 1244 passed, 0 failed on the final run. `larp-loader`'s `console_insn` tests
  (`a_zero_loop_becomes_plain_stores`, `a_wait_faults_once`) fail now and then.
- Not run in the game when this was written; the owner has since been running it (from 16:12 on
  2026-12-07), with no result reported.

## Overlaps where larp-main was kept (DILIH version dropped)

- Keyboard and mouse: upstream `mousehook` / `mapmouse` / `mouse.rs` instead of DILIH's
  `mnk` / `binds` / `menumouse` / `mouselook`. `lifecycle.rs` is upstream's, because DILIH's
  window-input path routes to the dropped mouse code.
- F10 settings menu and its numbering (`larp-game/src/settings.rs` is upstream's; DILIH had
  `dlss-rr=3` / `dittosr=4`, upstream has `dittosr=3` plus a different choice list).
- XMA audio, DirectStorage cache, pipeline lists / warm-up / cache dir.
- MFG unlocker, DLSS and frame generation (`slfg` / `mfg`, not DILIH's Skodar / Streamline).
- Overlay, reflex, `nvprofile`, lane analysis in `lower.rs` (DILIH's `lanes.rs` dropped).
- `draw`, `hudless`, `pipeline` files restored from upstream (DILIH versions referenced the
  dropped Skodar / streamline / gbuffer / `pipeline::refused` APIs).

## DILIH-only features kept

- `launcher/`, `docs/launchers/*.bat`, `docs/controls.example.ini`, `.github/CODEOWNERS`.
- `xtask` asset policy and its tests (see "Asset policy" below).
- `by_hash` tables (`NO_VIGNETTE`, `OPT_PASSES`), `larp-shader` levers and its post-fx word patches. (The picture pass
  `larp-gpu/src/postfx.rs`, `LARP_LUMASHARPEN` and `LARP_VIBRANCE`, compiles but nothing calls it.)
- `posfetch` and the `shader_replace` `VARIANTS` table.
- AVX2 BCPack decoder, `cpus` thread pools, CAS, audio gain (`LARP_AUDIO_GAIN`, ported into
  upstream's `audio.rs`).
- `hookguard`, `recguard`, `stallfeed`, `cardwait`, `scatter`, range-allocator hook
  (`hooks.rs`), vendor line.
- `precompile` command (adapted to upstream's `created::visit_list` / `drawn()` / `quads()`).
- `build.rs`: `LARP_SHADERS_DIR` (external shader sources).

## Changes made by the merge that you should know about

- Seven tiled-shadow shader hashes were removed from `stripped_gone.rs` and `LOOPS_OPEN` in
  `by_hash.rs` (`804b342cb4b9d1e9`, `f133e35efed2a48a`, `20b78ee12ecdb57d`, `ce79e9eba7ae0348`,
  `fa0bd10a35bfef3c`, `922e1d0ee1e19a85`, `be6ce5d849d51127`). Upstream implements those shaders,
  so keeping them in the "gone" list made the `WHOLE` and `STRIPPED_GONE` tables overlap and
  failed the xtask test.
- `shader_replace.rs`: upstream's flow plus the DILIH `VARIANTS` lookup (only when `posfetch::on()`).
- `host.rs`: upstream's host with `slfg` restored, plus `vendor::at_device`,
  `posfetch::after_device`, `cardwait`, `scatter`, and the DILIH DRED mark using
  `pipeline::blobs_dir()`.

## Not ported / known losses (candidates for follow-up)

- **Dormant DILIH modules.** Some DILIH modules compile but nothing calls them, because the
  feature that used them was an overlap where upstream won. They are harmless; wire them in or
  delete them later.
- **i18n (restored 2026-12-07).** The four files `sharpen.rs`, `cardmem.rs`, `hostmem.rs` and
  `planes.rs` had lost their upstream `larp_core::i18n` calls (the merge had taken DILIH's
  plain-English versions). The calls are back. Sharpen's status line names the active sharpener
  (CAS or NIS), so it uses four new keys (`status.sharpen_failed`, `status.sharpen_on_dlss`,
  `status.sharpen_on_dlss_mode`, `status.sharpen_ditto`) in all ten locales. The first three are
  derived from the existing NIS translations; the `status.sharpen_ditto` translations are mine and
  have not been reviewed by a native speaker. The older `status.sharpen_nis*` keys are now unused.
- **Capability detection (ported 2026-12-07).** DILIH's `hostcaps` module was already wired into
  `host.rs` (mesh shaders, GPU upload heaps, vendor line / wave width). Ported on top of
  larp-main's files: the per-pipeline check of a pipeline's features against the card
  (`pipeline/host.rs`, `hostcaps::lacks`), `LARP_PRETEND_GPU` and the NVIDIA-only gate in
  `dlss.rs` / `dlssfg.rs` / `reflex.rs`, and DILIH's rule that "DLSS asked" on a non-NVIDIA card
  falls back to FSR frame generation.
- **Display mode, pipeline identity, plane size (checked 2026-12-07).** These were not dropped:
  `host.rs` carries DILIH's reworked versions, each a superset of larp-main's
  (`LARP_DISPLAY_MODE` starts borderless via the Alt+Enter path; `WindowsIdentity` has an extra
  `sdk` field; `output_mode::for_planes` is wrapped by the `NATIVE_OUTPUT` ultrawide override).
  The one thing missing was larp-main's `DARNER_DISPLAY_MODE` alias, which is back.
- DILIH `.githooks` are not installed (`core.hooksPath` is `/dev/null` in this clone).

## Update 2026-12-07: larpcity main and DILIH 1.2.4

Remotes: `origin` is this repository, `larp-upstream` is `larpcity/larp`, `dilih-upstream` is
`RicerBoy/DropItLikeItsHot`. Upstream push URLs are disabled.

- **larpcity/larp** `main` at `d256160` (75 commits) is a true git merge. DILIH's DRED mark and
  copy slabs sit beside upstream's switch words and `ownedslab`; the DILIH heap counter wraps
  upstream's mimalloc; `precompile` uses upstream's new pipeline-list API.
- **DILIH 1.2.4** is `dilih-upstream/next/1.2.4` (not released yet), applied against `ce8642f0`,
  the commit whose tree equals the 1.2.3 zip. It is a single commit without DILIH's history,
  because that history tracks the shaders. 1.2.4 changes no shaders.

Merged commit: `9e3b09fb13a516f2978ef20ae835a3f32560ff6f` (tag `dilih-124-merged`). Use it as the
base of the next DILIH merge.

**Behaviour that changed out of the box** (to bisect a regression, set the variable to `0`):

| Now on by default | Turn off with |
|---|---|
| Copy slabs (run beside larpcity's `ownedslab`, which is asked first for GPU-owned copies) | `LARP_COPY_SLABS=0` |
| One maker per new copy | `LARP_ONE_MAKER=0` |
| Buffers made ahead | `LARP_BUFFER_AHEAD=0` |
| Freed write-combined pages kept | `LARP_WC_KEEP=0` |
| Memory saver | `LARP_MEMORY_SAVER=0` |
| Record side thread priority | `LARP_RECORD_SIDE=0` |
| Priority boost kept | `LARP_PRIORITY_BOOST=0` |
| Denormals flushed on title threads | `LARP_DENORMALS=0` |
| Reflex is on only with frame generation, unless set in F10 | (set Reflex in F10) |
| Dynamic weather fix | `LARP_WEATHER_FIX=0` or `weather_fix = off` |

The `weather_fix` menu row's translations in the nine non-English locales are mine and have not
been reviewed by a native speaker.

Left out of 1.2.4 (owner kept larpcity's menu and overlay, or larpcity has the same thing):

- The F10 menu / F9 panel redesign: overlay files, fontdue and fonts, panel and controller
  settings, launcher rows, README sections.
- Skodar / Streamline changes, and the changes to `larp-gpu/src/nvprofile.rs` (including
  `LARP_NVPROFILE`): both files were already dropped in the first merge.
- DualSense auto triggers / lightbar, audio carry and Opus buffer fixes, stream auto budget
  (`LARP_STREAM_AUTO`), destroyed-window swap chain: larpcity's versions are kept.
- `LARP_KEPT_MAX_MB` is accepted as another name for `LARP_KEPT_MIPS_MB`.

(The memory watch, left out then, came in with the second re-merge above.)

Known test flake: `larp-loader`'s `console_insn::tests::a_zero_loop_becomes_plain_stores` fails
now and then; it did so before these merges too.

## Shaders

The 158 replacement shader files are **not tracked** in this repo (`/shaders/` is in
`.gitignore`). They live at `<workspace>\larp-shaders\replace`. Build with:

```powershell
$env:LARP_SHADERS_DIR = '<workspace>\larp-shaders'
cargo build --release -p larp
```

## Asset policy: relaxed for the merge (owner-approved, reversible)

DILIH's asset policy (`xtask/src/policy.rs`) rejected the merged tree in 16 places, so on
2026-12-07 the owner approved these changes, all in `xtask/src/policy.rs`:

- `MAX_FILE_SIZE` 640 KiB -> 768 KiB (`host.rs` is 735097 B, `lower.rs` is 715229 B).
- Allowed extensions `bat`, `ini`, `py` (`docs/launchers/*.bat`, `docs/controls.example.ini`,
  `tools/frame-report/*.py`).
- Allowed file name `CODEOWNERS`.
- `EXCEPTIONS` entry for `apps/larp/src/hud_virtual.rs` (hex runs are larp's own x86 patch bytes).

To go back to DILIH's stricter policy, revert those four edits and either split the two large
files or drop the DILIH-only files that trip it. `cargo test --workspace` passes with the
relaxed policy.
