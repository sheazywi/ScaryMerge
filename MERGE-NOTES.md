# Merge notes: larp-main + larp-dilih 1.2.3

This repository is the combination of two builds:

| Source | What it is | Where it lives |
|---|---|---|
| larp-main | Upstream `larpcity/larp` at `eb85fe3` (read-only clone, nothing pushed) | branch `main` (remote `origin`) |
| larp-dilih | "DropItLikeItsHot" 1.2.3 zip, overlaid on upstream base `459db13` | branch `dilih` (commit `8183ac8`) |
| merged | 3-way merge of the two, base `459db13` | branch `merged` (this one) |

The older base `459db13` was used on purpose. The DILIH snapshot predates some upstream work, so
merging against a newer base would have silently deleted upstream changes.

Policy chosen by the owner: **larp-main wins wherever both builds implement the same feature.
DILIH-only extras are ported on top.** Nothing was pushed anywhere.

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
- **Lost i18n strings.** DILIH-added translation strings in the sharpen, cardmem, hostmem and
  planes areas were lost where upstream's version of those files was kept. Not yet checked how
  the UI renders those labels.
- **`host.rs` capability detection.** DILIH's extra capability-detection paths were not carried
  over where they depended on the dropped Skodar / Streamline code.
- DILIH `.githooks` are not installed (`core.hooksPath` is `/dev/null` in this clone).

## Shaders

The 158 replacement shader files are **not tracked** in this repo (`/shaders/` is in
`.gitignore`). They live at `M:\GTA6\ScaryMerge\larp-shaders\replace`. Build with:

```powershell
$env:LARP_SHADERS_DIR = 'M:\GTA6\ScaryMerge\larp-shaders'
cargo build --release -p larp
```

## Asset policy: currently FAILS, intentionally not changed

`cargo test -p xtask` includes DILIH's asset policy (`xtask/src/policy.rs`). The merged tree
violates it in these places:

| Path | Violation |
|---|---|
| `.github/CODEOWNERS` | name not in allowlist |
| `docs/controls.example.ini` | extension `ini` not allowed |
| `docs/launchers/*.bat` (9 files) | extension `bat` not allowed |
| `tools/frame-report/frame_report.py`, `tools/frame-report/test_frame_report.py` | extension `py` not allowed |
| `apps/larp/src/hud_virtual.rs` | run of 528 hex digits (looks like embedded binary data) |
| `crates/larp-gpu/src/host.rs` (735097 B) | over the 655360 B file-size limit |
| `crates/larp-shader/src/emit/lower.rs` (715229 B) | over the 655360 B file-size limit |

I planned to relax the policy (allow `bat` / `ini` / `py` / `CODEOWNERS`, raise the size limit to
768 KiB, add an exception for `hud_virtual.rs`), but editing a guardrail is the owner's call, so
I did not. Options: apply that change yourself, split the two large files, or drop the
DILIH-only files that trip it. All other `cargo test` targets pass.
