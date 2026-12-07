# Merge notes: larp-main + larp-dilih 1.2.3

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
zip-logs, the memory-speed warning, no cursor with a pad, Alt+Enter.

**Not ported** (new in DILIH, would need wiring into larpcity's menu, input or window code):
any resolution, safe-settings guard, monitor choice, frame cap and pacing, HDR tone mapping,
video memory limit, first-person field of view, Exit Game, owned add-ons, the new keyboard and
mouse keymap, two stuck-mouse fixes (larpcity pull requests #1889, #1890), button prompts that
follow the last input, `LARP_DLSS_REUSE`, `LARP_HEAPFEED_SHARDS`, `LARP_INFLATE=fast`, the MFG
unlock (larpcity has its own), CPU usage on the performance panel, the DILIH icon.

For the next DILIH merge the base **stays** the local tag `dilih-124-merged` (`9ec0a3ae`): only
four commits of `9ec0a3ae..92714ee5` were picked, so the rest must show up again.

Also changed:

- The overlay (F10 menu, panels) is recorded with the back buffer as a copy destination again;
  the first merge left it a render target.
- `host.rs` was over the asset policy's size limit: its larger test modules are now files under
  `host/`. An upstream CI script the policy does not allow was removed with its step. The policy
  itself is unchanged. Both will conflict whenever larpcity edits those tests or that script;
  raising `MAX_FILE_SIZE` and allowing `.cjs` instead is the owner's call.
- The VR work moved out of this repository, to `M:\GTA6\gtavr-xr` (`integrations\larp\`). It is
  still based on `cb1384bd`, the build before this re-merge.
- Tests: 1244 passed, 0 failed on the final run. `larp-loader`'s `console_insn` tests
  (`a_zero_loop_becomes_plain_stores`, `a_wait_faults_once`) fail now and then.
- This build has **not been run in the game** yet.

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
- `by_hash` tables (`NO_VIGNETTE`, `OPT_PASSES`), `larp-shader` levers and post-fx.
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
`.gitignore`). They live at `M:\GTA6\ScaryMerge\larp-shaders\replace`. Build with:

```powershell
$env:LARP_SHADERS_DIR = 'M:\GTA6\ScaryMerge\larp-shaders'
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
