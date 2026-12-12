//! The new look's rows for what the layer reads at its start from
//! elsewhere than the settings file: the start options kept in the menu's
//! own file (read by `larp run` before the title starts, the environment
//! and the command line going first), the mouse and camera lines of
//! `controls.ini` (read by `crate::modules::gameinput`), and NVIDIA's
//! shader heap (read at the start, set by `larp nv-profile` as
//! Administrator).

use std::path::PathBuf;
use std::sync::Mutex;

use super::State;
use super::menu;

/// Where a start option is kept.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Store {
    /// The menu's own file, by its key.
    Menu,
    /// `controls.ini`, by its key.
    Controls,
    /// Configuration beside the optional VI-Ultrawide DLL.
    Wide,
}

/// A row the layer takes at its next start.
pub(super) struct Start {
    pub(super) key: &'static str,
    pub(super) store: Store,
    /// Its values as kept and the message key of each one's name (or the
    /// name itself when it has no key); the first is the default.
    pub(super) values: &'static [(&'static str, &'static str)],
    /// The variable or option of the command line that goes first.
    pub(super) first: Option<&'static str>,
}

const OFF_ON: &[(&str, &str)] = &[("0", "menu.choice.off"), ("1", "menu.choice.on")];
const ON_OFF: &[(&str, &str)] = &[("1", "menu.choice.on"), ("0", "menu.choice.off")];

/// Every start option, by its key in `LAYOUT` (`+key`).
pub(super) const STARTS: &[Start] = &[
    Start {
        key: "vehicle_auto_center",
        store: Store::Controls,
        values: &[("1", "menu.choice.on"), ("auto", "menu.choice.auto"), ("0", "menu.choice.off")],
        first: Some("LARP_VEHICLE_AUTO_CENTER"),
    },
    Start {
        key: "sensitivity",
        store: Store::Controls,
        values: &[("1", "1"), ("0.25", "0.25"), ("0.5", "0.5"), ("0.75", "0.75"), ("1.25", "1.25"), ("1.5", "1.5"), ("2", "2"), ("3", "3")],
        first: Some("LARP_MOUSE_SENS"),
    },
    Start { key: "invert_y", store: Store::Controls, values: OFF_ON, first: Some("LARP_MOUSE_INVERT_Y") },
    Start { key: "wheel_invert", store: Store::Controls, values: OFF_ON, first: Some("LARP_WHEEL_SCROLL_INVERT") },
    Start {
        key: "controls",
        store: Store::Menu,
        values: &[("auto", "menu.choice.auto"), ("mnk", "look.controls.mnk"), ("pad", "look.controls.pad")],
        first: Some("LARP_CONTROLS"),
    },
    Start {
        key: "prompts",
        store: Store::Menu,
        values: &[("auto", "menu.choice.auto"), ("xbox", "Xbox"), ("playstation", "PlayStation"), ("nintendo", "Nintendo"), ("keys", "look.prompts.keys")],
        first: Some("LARP_PROMPTS"),
    },
    Start {
        key: "ds_triggers",
        store: Store::Menu,
        values: &[("auto", "menu.choice.auto"), ("1", "menu.choice.on"), ("0", "menu.choice.off")],
        first: Some("LARP_DS_TRIGGERS"),
    },
    Start {
        key: "ds_trigger_strength",
        store: Store::Menu,
        values: &[
            ("strong", "look.intensity.strong"),
            ("medium", "look.intensity.medium"),
            ("weak", "look.intensity.weak"),
            ("off", "menu.choice.off"),
        ],
        first: Some("LARP_DS_TRIGGER_STRENGTH"),
    },
    Start {
        key: "ds_lightbar",
        store: Store::Menu,
        values: &[
            ("dynamic", "look.lightbar.dynamic"),
            ("off", "menu.choice.off"),
            ("blue", "look.lightbar.blue"),
            ("red", "look.lightbar.red"),
            ("amber", "look.lightbar.amber"),
            ("magenta", "look.lightbar.magenta"),
            ("white", "look.lightbar.white"),
        ],
        first: Some("LARP_DS_LIGHTBAR"),
    },
    Start {
        key: "ds_haptics",
        store: Store::Menu,
        values: &[("auto", "menu.choice.auto"), ("1", "menu.choice.on"), ("0", "menu.choice.off")],
        first: Some("LARP_DS_HAPTICS"),
    },
    Start {
        key: "haptics_gain",
        store: Store::Menu,
        values: &[
            ("8", "+8 dB"),
            ("0", "0 dB"),
            ("4", "+4 dB"),
            ("6", "+6 dB"),
            ("10", "+10 dB"),
            ("12", "+12 dB"),
            ("14", "+14 dB"),
        ],
        first: Some("LARP_HAPTICS_GAIN_DB"),
    },
    Start { key: "mfg_unlocker", store: Store::Menu, values: OFF_ON, first: Some("LARP_MFG_UNLOCKER") },
    Start {
        key: "fg_backend",
        store: Store::Menu,
        values: &[("ngx", "look.fg_backend.larp"), ("streamline", "Streamline")],
        first: Some("LARP_FG_BACKEND"),
    },
    Start {
        key: "perf_overlay",
        store: Store::Menu,
        values: &[("0", "menu.choice.off"), ("mini", "look.perf.small"), ("1", "look.perf.medium")],
        first: Some("LARP_PERF_OVERLAY"),
    },
    Start { key: "advisor", store: Store::Menu, values: ON_OFF, first: Some("LARP_NO_ADVISOR") },
    Start {
        key: "panel_shown",
        store: Store::Menu,
        values: &[("0", "menu.choice.off"), ("mini", "look.perf.small"), ("1", "look.perf.medium")],
        first: None,
    },
    Start {
        key: "panel_scale",
        store: Store::Menu,
        values: &[("50", "50%"), ("60", "60%"), ("70", "70%"), ("80", "80%"), ("90", "90%"), ("100", "100%"), ("110", "110%"), ("120", "120%"), ("130", "130%"), ("140", "140%"), ("150", "150%")],
        first: Some("LARP_PANEL_SCALE"),
    },
    Start {
        key: "panel_corner",
        store: Store::Menu,
        values: &[
            ("top-left", "look.corner.top_left"),
            ("top-right", "look.corner.top_right"),
            ("bottom-left", "look.corner.bottom_left"),
            ("bottom-right", "look.corner.bottom_right"),
        ],
        first: Some("LARP_PANEL_CORNER"),
    },
    Start {
        key: "panel_opacity",
        store: Store::Menu,
        values: &[("50", "50%"), ("0", "0%"), ("25", "25%"), ("75", "75%"), ("100", "100%")],
        first: Some("LARP_PANEL_OPACITY"),
    },
    Start {
        key: "panel_color",
        store: Store::Menu,
        values: &[("black", "look.color.black"), ("plum", "look.color.plum"), ("graphite", "look.color.graphite"), ("navy", "look.color.navy"), ("petrol", "look.color.petrol"), ("forest", "look.color.forest"), ("wine", "look.color.wine"), ("violet", "look.color.violet"), ("brown", "look.color.brown"), ("midnight", "look.color.midnight")],
        first: Some("LARP_PANEL_COLOR"),
    },
    Start { key: "panel_small_detail", store: Store::Menu, values: ON_OFF, first: Some("LARP_PANEL_SMALL_DETAIL") },
    Start {
        key: "display_mode",
        store: Store::Menu,
        values: &[("windowed", "look.display.windowed"), ("borderless", "look.display.borderless")],
        first: Some("LARP_DISPLAY_MODE"),
    },
    Start { key: "stretch", store: Store::Menu, values: OFF_ON, first: Some("LARP_STRETCH") },
    Start {
        key: "stream_budget",
        store: Store::Menu,
        values: &[("", "menu.value.default"), ("2000", "2000 MB"), ("3000", "3000 MB"), ("4000", "4000 MB"), ("5000", "5000 MB"), ("6000", "6000 MB")],
        first: Some("--stream-budget"),
    },
    Start {
        key: "card_budget",
        store: Store::Menu,
        values: &[("", "menu.value.default"), ("4096", "4096 MB"), ("6144", "6144 MB"), ("8192", "8192 MB"), ("10240", "10240 MB"), ("12288", "12288 MB")],
        first: Some("--card-budget"),
    },
    Start {
        key: "graphics_preset",
        store: Store::Menu,
        values: &[
            ("performance", "menu.choice.performance"),
            ("restore", "look.preset.performance.restore"),
        ],
        first: None,
    },
    Start { key: "sm_preload_threads", store: Store::Menu, values: &[("auto", "menu.choice.auto"), ("low", "low"), ("medium", "medium"), ("high", "high"), ("max", "max"), ("2", "2"), ("4", "4"), ("8", "8"), ("12", "12"), ("16", "16"), ("24", "24"), ("32", "32")], first: Some("LARP_PRELOAD_THREADS") },
    Start { key: "sm_subrender_workers", store: Store::Menu, values: &[("default", "menu.value.default"), ("auto", "menu.choice.auto"), ("6", "6"), ("8", "8"), ("10", "10"), ("12", "12")], first: Some("LARP_SUBRENDER_WORKERS") },
    Start { key: "sm_shader_pack", store: Store::Menu, values: &[("merged", "Launcher default"), ("combined", "ScaryMerge combined"), ("larp", "LARP"), ("vodka", "VODKA"), ("ocean", "OceanDrive"), ("darner", "Darner"), ("gim", "GimzzyLarp")], first: Some("LARP_SHADER_PACK") },
    Start { key: "sm_xefg", store: Store::Menu, values: &[("0", "Off"), ("2", "2x"), ("3", "3x"), ("4", "4x")], first: Some("LARP_XESS_FG") },
    Start { key: "sm_aniso16", store: Store::Menu, values: OFF_ON, first: Some("LARP_ANISO_16") },
    Start { key: "sm_vrs", store: Store::Menu, values: OFF_ON, first: Some("LARP_VRS") },
    Start { key: "sm_barrier_dedup", store: Store::Menu, values: OFF_ON, first: Some("LARP_BARRIER_DEDUP") },
    Start { key: "sm_scoped_copy_barrier", store: Store::Menu, values: OFF_ON, first: Some("LARP_SCOPED_COPY_BARRIER") },
    Start { key: "sm_pipeline_blobs", store: Store::Menu, values: ON_OFF, first: Some("LARP_PIPELINE_BLOBS") },
    Start { key: "sm_pipeline_blobs_memory_mb", store: Store::Menu, values: &[("default", "menu.value.default"), ("64", "64"), ("128", "128"), ("256", "256"), ("512", "512"), ("1024", "1024")], first: Some("LARP_PIPELINE_BLOBS_MEMORY_MB") },
    Start { key: "sm_warm_manifest", store: Store::Menu, values: &[("on", "Enabled"), ("verify", "Verify"), ("0", "Disabled")], first: Some("LARP_WARM_MANIFEST") },
    Start { key: "sm_keep_drawn_pipelines", store: Store::Menu, values: ON_OFF, first: Some("LARP_KEEP_DRAWN_PIPELINES") },
    Start { key: "sm_gi_ultra_fix", store: Store::Menu, values: ON_OFF, first: Some("LARP_GI_ULTRA_FIX") },
    Start { key: "sm_hair_tile_shadows", store: Store::Menu, values: ON_OFF, first: Some("LARP_HAIR_TILE_SHADOWS") },
    Start { key: "sm_view_slack", store: Store::Menu, values: ON_OFF, first: Some("LARP_VIEW_SLACK") },
    Start { key: "sm_no_aim_vignette", store: Store::Menu, values: OFF_ON, first: Some("LARP_NO_AIM_VIGNETTE") },
    Start { key: "sm_no_lens_flare", store: Store::Menu, values: OFF_ON, first: Some("LARP_NO_LENS_FLARE") },
    Start { key: "sm_bypass_game_taa", store: Store::Menu, values: OFF_ON, first: Some("LARP_BYPASS_GAME_TAA") },
    Start { key: "sm_rt_struct_cache", store: Store::Menu, values: &[("off", "Disabled"), ("report", "Report"), ("verify", "Verify"), ("1", "Reuse")], first: Some("LARP_RT_STRUCT_CACHE") },
    Start { key: "sm_rt_struct_cache_mb", store: Store::Menu, values: &[("64", "64"), ("16", "16"), ("32", "32"), ("128", "128"), ("256", "256")], first: Some("LARP_RT_STRUCT_CACHE_MB") },
    Start { key: "sm_rt_struct_cache_secs", store: Store::Menu, values: &[("30", "30"), ("5", "5"), ("10", "10"), ("15", "15"), ("60", "60"), ("120", "120")], first: Some("LARP_RT_STRUCT_CACHE_SECS") },
    Start { key: "sm_native_dlaa", store: Store::Menu, values: ON_OFF, first: Some("LARP_NATIVE_DLAA") },
    Start { key: "sm_dlss_preset", store: Store::Menu, values: &[("M", "M"), ("0", "Driver"), ("A", "A"), ("B", "B"), ("C", "C"), ("D", "D"), ("E", "E"), ("F", "F"), ("G", "G"), ("H", "H"), ("I", "I"), ("J", "J"), ("K", "K"), ("L", "L"), ("N", "N"), ("O", "O")], first: Some("LARP_DLSS_PRESET") },
    Start { key: "sm_dlss_rr_preset", store: Store::Menu, values: &[("default", "menu.value.default"), ("d", "D"), ("e", "E"), ("f", "F")], first: Some("LARP_DLSS_RR_PRESET") },
    Start { key: "sm_dlss_crop_padding", store: Store::Menu, values: OFF_ON, first: Some("LARP_DLSS_CROP_PADDING") },
    Start { key: "sm_dlss_jitter", store: Store::Menu, values: &[("default", "menu.value.default"), ("negate", "Reverse")], first: Some("LARP_DLSS_JITTER") },
    Start { key: "sm_sharpen_mode", store: Store::Menu, values: &[("nis", "NVIDIA NIS"), ("cas", "AMD CAS")], first: Some("LARP_SHARPEN_MODE") },
    Start { key: "sm_fsr_version", store: Store::Menu, values: &[("auto", "menu.choice.auto"), ("3", "3"), ("3.1", "3.1"), ("4", "4")], first: Some("LARP_FSR_VERSION") },
    Start { key: "sm_fsr_auto_exposure", store: Store::Menu, values: ON_OFF, first: Some("LARP_FSR_AUTO_EXPOSURE") },
    Start { key: "sm_fsr_pre_exposure", store: Store::Menu, values: &[("default", "menu.value.default"), ("0.25", "0.25"), ("0.5", "0.5"), ("1", "1"), ("2", "2"), ("4", "4")], first: Some("LARP_FSR_PRE_EXPOSURE") },
    Start { key: "sm_fg_hudless", store: Store::Menu, values: ON_OFF, first: Some("LARP_FG_HUDLESS") },
    Start { key: "sm_tex_block_mb", store: Store::Menu, values: &[("64", "64 MiB"), ("auto", "Auto"), ("streaming", "VODKA streaming"), ("16", "16 MiB"), ("32", "32 MiB"), ("128", "128 MiB"), ("256", "256 MiB")], first: Some("LARP_TEX_BLOCK_MB") },
    Start { key: "sm_card_reserve_mb", store: Store::Menu, values: &[("auto", "menu.choice.auto"), ("64", "64"), ("128", "128"), ("256", "256"), ("512", "512"), ("768", "768"), ("1024", "1024"), ("2048", "2048")], first: Some("LARP_CARD_RESERVE_MB") },
    Start { key: "sm_kept_mips_mb", store: Store::Menu, values: &[("auto", "menu.choice.auto"), ("0", "0"), ("128", "128"), ("256", "256"), ("512", "512"), ("1024", "1024"), ("2048", "2048"), ("4096", "4096")], first: Some("LARP_KEPT_MIPS_MB") },
    Start { key: "sm_alias_residency", store: Store::Menu, values: &[("default", "menu.value.default"), ("high", "high")], first: Some("LARP_ALIAS_RESIDENCY") },
    Start { key: "sm_alias_share", store: Store::Menu, values: &[("auto", "menu.choice.auto"), ("0", "Disabled"), ("1", "Enabled")], first: Some("LARP_ALIAS_SHARE") },
    Start { key: "sm_views_table_trim", store: Store::Menu, values: ON_OFF, first: Some("LARP_VIEWS_TABLE_TRIM") },
    Start { key: "sm_views_table_keep", store: Store::Menu, values: &[("16384", "16384"), ("0", "0"), ("4096", "4096"), ("8192", "8192"), ("32768", "32768"), ("65536", "65536")], first: Some("LARP_VIEWS_TABLE_KEEP") },
    Start { key: "sm_views_table_spare", store: Store::Menu, values: &[("4", "4"), ("0", "0"), ("1", "1"), ("2", "2"), ("8", "8"), ("16", "16"), ("32", "32")], first: Some("LARP_VIEWS_TABLE_SPARE") },
    Start { key: "sm_layout_cache", store: Store::Menu, values: ON_OFF, first: Some("LARP_LAYOUT_CACHE") },
    Start { key: "sm_texture_at_cache", store: Store::Menu, values: OFF_ON, first: Some("LARP_TEXTURE_AT_CACHE") },
    Start { key: "sm_mem_watch", store: Store::Menu, values: ON_OFF, first: Some("LARP_MEM_WATCH") },
    Start { key: "sm_mem_trim_pct", store: Store::Menu, values: &[("0", "Disabled"), ("80", "80%"), ("85", "85%"), ("90", "90%"), ("95", "95%"), ("100", "100%")], first: Some("LARP_MEM_TRIM_PCT") },
    Start { key: "sm_driver_cache_trim", store: Store::Menu, values: &[("default", "menu.value.default"), ("0", "Disabled"), ("15", "15 s"), ("30", "30 s"), ("60", "60 s"), ("120", "120 s")], first: Some("LARP_DRIVER_CACHE_TRIM") },
    Start { key: "sm_dstorage_workers", store: Store::Menu, values: &[("auto", "menu.choice.auto"), ("1", "1"), ("2", "2"), ("4", "4"), ("6", "6"), ("8", "8"), ("12", "12"), ("16", "16")], first: Some("LARP_DSTORAGE_WORKERS") },
    Start { key: "sm_dstorage_order", store: Store::Menu, values: &[("oldest", "Oldest first"), ("fair", "Fair share")], first: Some("LARP_DSTORAGE_ORDER") },
    Start { key: "sm_dstorage_staging_mb", store: Store::Menu, values: &[("default", "menu.value.default"), ("16", "16"), ("32", "32"), ("64", "64"), ("128", "128"), ("256", "256"), ("512", "512")], first: Some("LARP_DSTORAGE_STAGING_MB") },
    Start { key: "sm_inflate", store: Store::Menu, values: &[("default", "Rust zlib"), ("fast", "libdeflate")], first: Some("LARP_INFLATE") },
    Start { key: "sm_dstorage_cache_gb", store: Store::Menu, values: &[("default", "menu.value.default"), ("0", "Read only"), ("2", "2 GiB"), ("4", "4 GiB"), ("8", "8 GiB"), ("16", "16 GiB"), ("32", "32 GiB")], first: Some("LARP_DSTORAGE_CACHE_GB") },
    Start { key: "sm_dstorage_hit_direct", store: Store::Menu, values: ON_OFF, first: Some("LARP_DSTORAGE_HIT_DIRECT") },
    Start { key: "sm_dstorage_same", store: Store::Menu, values: OFF_ON, first: Some("LARP_DSTORAGE_SAME") },
    Start { key: "sm_audio_gain", store: Store::Menu, values: &[("1", "100%"), ("0.25", "25%"), ("0.5", "50%"), ("0.75", "75%"), ("1.25", "125%"), ("1.5", "150%"), ("2", "200%")], first: Some("LARP_AUDIO_GAIN") },
    Start { key: "sm_audio_buffer_ms", store: Store::Menu, values: &[("default", "menu.value.default"), ("20", "20 ms"), ("40", "40 ms"), ("60", "60 ms"), ("80", "80 ms"), ("100", "100 ms"), ("150", "150 ms"), ("200", "200 ms")], first: Some("LARP_AUDIO_DEVICE_MS") },
    Start { key: "sm_audio_lock", store: Store::Menu, values: OFF_ON, first: Some("LARP_AUDIO_LOCK") },
    Start { key: "sm_mouse_camera", store: Store::Menu, values: &[("1", "Direct"), ("0", "Emulated stick")], first: Some("LARP_MOUSE_CAMERA") },
    Start { key: "sm_map_mouse", store: Store::Menu, values: &[("1", "Cursor"), ("wheel", "Wheel only"), ("0", "Disabled")], first: Some("LARP_MAP_MOUSE") },
    Start { key: "uw_enabled", store: Store::Wide, values: &[("0", "Disabled"), ("1", "Enabled")], first: None },
    Start { key: "uw_auto_res", store: Store::Wide, values: &[("true", "Automatic"), ("false", "Disabled")], first: None },
    Start { key: "uw_borderless_fullscreen", store: Store::Wide, values: &[("false", "Disabled"), ("true", "Fit"), ("stretch", "Stretch")], first: None },
    Start { key: "uw_loading_art", store: Store::Wide, values: &[("fit", "Fit"), ("fill", "Fill")], first: None },
    Start { key: "uw_disable_upscaling", store: Store::Wide, values: &[("off", "Unchanged"), ("game", "Game only"), ("full", "Full")], first: None },
    Start { key: "uw_fov_scale", store: Store::Wide, values: &[("1", "Default"), ("0.8", "0.8"), ("0.9", "0.9"), ("1.1", "1.1"), ("1.2", "1.2"), ("1.3", "1.3"), ("1.4", "1.4"), ("1.5", "1.5"), ("1.75", "1.75"), ("2", "2")], first: None },
    Start { key: "uw_hud_scale", store: Store::Wide, values: &[("1", "Default"), ("0.8", "0.8"), ("0.9", "0.9"), ("1.1", "1.1"), ("1.2", "1.2"), ("1.3", "1.3"), ("1.5", "1.5"), ("1.75", "1.75"), ("2", "2")], first: None },
    Start { key: "uw_safezone_min_x", store: Store::Wide, values: &[("0.93", "0.93"), ("0.75", "0.75"), ("0.67", "0.67"), ("0.5", "0.5"), ("0.33", "0.33"), ("0.25", "0.25"), ("0.1", "0.1")], first: None },
    Start { key: "uw_safezone_min_y", store: Store::Wide, values: &[("0.93", "0.93"), ("0.75", "0.75"), ("0.67", "0.67"), ("0.5", "0.5"), ("0.33", "0.33"), ("0.25", "0.25"), ("0.1", "0.1")], first: None },
    Start { key: "sm_pix_markers", store: Store::Menu, values: OFF_ON, first: Some("LARP_PIX_MARKERS") },
    Start { key: "sm_card_times", store: Store::Menu, values: OFF_ON, first: Some("LARP_CARD_TIMES") },
    Start { key: "sm_memory_line", store: Store::Menu, values: OFF_ON, first: Some("LARP_MEMORY_LINE") },
    Start { key: "sm_dlss_log", store: Store::Menu, values: OFF_ON, first: Some("LARP_DLSS_LOG") },
];

/// Resolve only declared values. Never turn arbitrary INI keys into environment variables.
pub fn build_choices(settings: &std::path::Path) -> Vec<(&'static str, &'static str)> {
    let values = super::menu_values(settings);
    STARTS.iter().filter_map(|row| {
        let var = row.first?;
        let choice = values.get(row.key)?;
        build_choice(row, choice, std::env::var_os(var).is_some()).map(|v| (var, v))
    }).collect()
}

fn build_choice(row: &Start, raw: &str, overridden: bool) -> Option<&'static str> {
    if overridden || !row.key.starts_with("sm_") {
        return None;
    }
    // Resetting a row restores the original runtime policy, including hardware detection.
    row.values.iter().skip(1).find(|(v, _)| v.eq_ignore_ascii_case(raw)).map(|v| v.0)
}

fn wide_path() -> std::io::Result<PathBuf> {
    Ok(std::env::current_exe()?.with_file_name("uw-options.ini"))
}

fn wide_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (k, v) = line.split(['/', ';', '#']).next()?.split_once('=')?;
        k.trim().eq_ignore_ascii_case(key).then(|| v.trim().to_ascii_lowercase())
    })
}

fn wide_set(path: &std::path::Path, key: &str, value: &str) -> std::io::Result<()> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let mut found = false;
    let mut lines: Vec<_> = text.lines().map(|line| {
        if wide_value(line, key).is_some() {
            found = true;
            let comment = line.find(['/', ';', '#']).map(|i| &line[i..]).unwrap_or("");
            format!("{key} = {value} {comment}").trim_end().to_owned()
        } else {
            line.to_owned()
        }
    }).collect();
    if !found {
        lines.push(format!("{key} = {value}"));
    }
    super::save(path, &(lines.join("\r\n") + "\r\n"))
}

pub(super) fn wide_installed() -> bool {
    wide_path().is_ok_and(|path| path.with_file_name("dxgi.dll").is_file())
}

pub(super) fn pending(i: usize, selected: usize) -> bool {
    let row = &STARTS[i];
    if !row.key.starts_with("sm_") || fixed(i) {
        return false;
    }
    let running = row.first.and_then(|var| std::env::var(var).ok());
    let wanted = (selected != 0).then_some(row.values[selected].0);
    running.as_deref() != wanted
}

pub(super) fn start(key: &str) -> Option<usize> {
    STARTS.iter().position(|s| s.key == key)
}

/// A value's name as shown.
pub(super) fn name(text: &'static str) -> &'static str {
    larp_core::i18n::lookup(text).unwrap_or(text)
}

/// The `controls.ini` the layer reads: the first of its places that is
/// there (as `crate::modules::gameinput` looks), else one beside larp.exe.
fn controls_path() -> PathBuf {
    let mut places = Vec::new();
    if let Ok(p) = std::env::var("LARP_CONTROLS_INI")
        && !p.trim().is_empty()
    {
        places.push(PathBuf::from(p.trim()));
    }
    let exe = std::env::current_exe().ok();
    if let Some(root) = exe.as_deref().and_then(|e| e.parent()).and_then(|p| p.parent()) {
        places.push(root.join("controls.ini"));
        places.push(root.join("data").join("7952987A").join("controls.ini"));
    }
    let beside = exe.as_deref().and_then(|e| e.parent()).map(|b| b.join("controls.ini"));
    places.extend(beside.clone());
    if let Ok(cwd) = std::env::current_dir() {
        places.push(cwd.join("controls.ini"));
    }
    places.into_iter().find(|p| p.is_file()).or(beside).unwrap_or_else(|| PathBuf::from("controls.ini"))
}

fn controls_value(key: &str) -> Option<String> {
    controls_value_at(&controls_path(), key)
}

/// `key`'s value in the `controls.ini` at `path`, decoded as the game reads
/// it (UTF-16 or a code page too).
fn controls_value_at(path: &std::path::Path, key: &str) -> Option<String> {
    controls_value_in(&crate::modules::gameinput::mouse::decode_controls(&std::fs::read(path).ok()?), key)
}

/// `key`'s value in a `controls.ini` text as the game reads it
/// (`crate::modules::gameinput::mouse`): its last line, empty values and a
/// byte order mark skipped.
fn controls_value_in(text: &str, key: &str) -> Option<String> {
    crate::modules::gameinput::mouse::parse_ini_text(text).remove(&key.to_ascii_lowercase())
}

/// `key = to` in `controls.ini`, its other lines kept.
fn set_controls_value(key: &str, to: &str) -> std::io::Result<()> {
    set_controls_value_at(&controls_path(), key, to)
}

/// `key = to` in the `controls.ini` at `path`, decoded as the game reads it
/// (UTF-16 or a code page too). A file that is there but cannot be read is
/// left as it is: written from nothing, it would lose every other line.
fn set_controls_value_at(path: &std::path::Path, key: &str, to: &str) -> std::io::Result<()> {
    let text = match std::fs::read(path) {
        Ok(bytes) => crate::modules::gameinput::mouse::decode_controls(&bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            tracing::warn!(path = %path.display(), %e, "controls.ini not read, so not written");
            return Err(e);
        }
    };
    let mut found = false;
    let mut out: Vec<String> = text
        .lines()
        .map(|l| {
            let k = l.split([';', '#']).next().unwrap_or("").split_once('=').map(|(k, _)| k.trim().to_owned());
            // (A byte order mark before the first key is kept, not taken as part of it.)
            if k.is_some_and(|k| k.trim_start_matches('\u{FEFF}').eq_ignore_ascii_case(key)) {
                found = true;
                let bom = if l.starts_with('\u{FEFF}') { "\u{FEFF}" } else { "" };
                format!("{bom}{key} = {to}")
            } else {
                l.to_owned()
            }
        })
        .collect();
    if !found {
        out.push(format!("{key} = {to}"));
    }
    std::fs::write(path, out.join("\r\n") + "\r\n")
}

/// The index of a start option's value as kept (0, the default, when not kept).
pub(super) fn current(s: &State, i: usize) -> usize {
    if STARTS[i].key == "graphics_preset" {
        return usize::from(performance_backup_available(s));
    }
    let o = &STARTS[i];
    if o.key == "panel_shown" {
        // (What shows now: F9 changes it too.)
        return larp_gpu::overlay::perf::size() as usize;
    }
    if o.key.starts_with("sm_") && fixed(i)
        && let Some(value) = o.first.and_then(|var| std::env::var(var).ok())
        && let Some(at) = o.values.iter().position(|(v, _)| v.eq_ignore_ascii_case(value.trim()))
    {
        return at;
    }
    let kept = match o.store {
        Store::Menu => menu::value(s, o.key),
        Store::Controls => controls_value(o.key),
        Store::Wide => wide_path().ok().and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|text| wide_value(&text, &o.key[3..])),
    };
    kept.and_then(|k| o.values.iter().position(|(v, _)| *v == k)).unwrap_or_else(|| default_of(o))
}

/// The value an option has when the file has none: the first, but for the panels' size, whose
/// default (100 %) is in the middle so that smaller sizes come before it.
fn default_of(o: &Start) -> usize {
    if o.key == "panel_scale" { o.values.iter().position(|(v, _)| *v == "100").unwrap_or(0) } else { 0 }
}

/// Whether what goes first (the environment, the command line) fixes the option.
pub(super) fn fixed(i: usize) -> bool {
    match STARTS[i].first {
        Some(first) if first.starts_with("--") => std::env::args().any(|a| a == first || a.starts_with(&format!("{first}="))),
        Some(var) => std::env::var_os(var).is_some_and(|v| !v.is_empty()) && !SET_BY_MENU.lock().unwrap_or_else(|e| e.into_inner()).contains(&var),
        None => false,
    }
}

/// The variables `larp run` set from the menu's file (not fixed by the user).
static SET_BY_MENU: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

/// Notes that `var` was set from the menu's file at the start.
pub fn set_by_menu(var: &'static str) {
    SET_BY_MENU.lock().unwrap_or_else(|e| e.into_inner()).push(var);
}

/// A start option set to its value `to` and kept.
pub(super) fn set(s: &mut State, i: usize, to: usize) {
    let o = &STARTS[i];
    let value = o.values[to].0;
    if o.key == "panel_shown" {
        // At once and not kept: the panel at the start is `perf_overlay`'s.
        larp_gpu::overlay::perf::set_size(larp_gpu::overlay::perf::Size::of(to as u32));
        println!("settings       menu: panel_shown -> {}", name(o.values[to].1));
        return;
    }
    match o.store {
        Store::Menu => menu::set_value(s, o.key, (to != default_of(o) && !value.is_empty()).then_some(value)),
        Store::Wide => {
            if let Err(error) = wide_path().and_then(|p| wide_set(&p, &o.key[3..], value)) {
                s.menu.note = Some(format!("Could not save uw-options.ini ({error})"));
                return;
            }
        }
        Store::Controls => {
            if let Err(e) = set_controls_value(o.key, value) {
                println!("settings       menu: controls.ini not written ({e})");
            }
        }
    }
    if o.key.starts_with("panel_") {
        // At once: the panels read it at their next painting.
        larp_gpu::overlay::panels::set(o.key, value);
        println!("settings       menu: {} -> {}", o.key, name(o.values[to].1));
        return;
    }
    if o.key == "display_mode" {
        // Also at once, as Alt+Enter does.
        let now = larp_gpu::set_borderless(value == "borderless");
        println!("settings       menu: display_mode -> {}{}", name(o.values[to].1), if now { "" } else { " at the next start" });
        return;
    }
    if o.key == "ds_trigger_strength" {
        crate::modules::gameinput::set_dualsense_trigger_intensity(value);
        println!("settings       menu: ds_trigger_strength -> {}", name(o.values[to].1));
        return;
    }
    if o.key == "ds_lightbar" {
        crate::modules::gameinput::set_dualsense_lightbar((value != "dynamic").then_some(value));
        println!("settings       menu: ds_lightbar -> {}", name(o.values[to].1));
        return;
    }
    if o.key == "ds_haptics" {
        let now = crate::modules::gameinput::set_dualsense_haptics(value);
        println!(
            "settings       menu: ds_haptics -> {}{}",
            name(o.values[to].1),
            if now { "" } else { " at the next start" }
        );
        return;
    }
    if o.key == "haptics_gain" {
        if let Ok(db) = value.parse::<f32>() {
            crate::modules::gameinput::set_dualsense_haptics_gain_db(db);
        }
        println!("settings       menu: haptics_gain -> {}", name(o.values[to].1));
        return;
    }
    println!("settings       menu: {} at the next start -> {}", o.key, name(o.values[to].1));
}

/// Alt+Enter switched the window (`larp_gpu::on_alt_enter`): the display
/// mode is kept as the menu's row keeps it, so the row shows what is on the
/// screen and the next start opens in it. Nothing is kept while the
/// environment or the command line fixes the option, as it goes first at the
/// next start anyway.
pub(super) fn alt_enter_switched(s: &mut State, borderless: bool) {
    let Some(i) = STARTS.iter().position(|o| o.key == "display_mode") else {
        return;
    };
    if fixed(i) {
        return;
    }
    let o = &STARTS[i];
    let wanted = if borderless { "borderless" } else { "windowed" };
    let to = o.values.iter().position(|(v, _)| *v == wanted).unwrap_or(0);
    if current(s, i) == to {
        return;
    }
    menu::set_value(s, o.key, (to != 0).then_some(o.values[to].0));
    println!("settings       Alt+Enter: display_mode -> {} (kept for the next start)", name(o.values[to].1));
}

const PERFORMANCE_SETTINGS: &[(&str, &str)] = &[
    ("upscaler_mode", "ultra performance"),
    ("texture_detail", "2 levels down"),
];
const PERFORMANCE_BACKUP_MARKER: &str = "performance_preset_backup";

fn performance_backup_key(key: &str) -> String {
    format!("{PERFORMANCE_BACKUP_MARKER}_{key}")
}

pub(super) fn performance_backup_available(s: &State) -> bool {
    menu::value(s, PERFORMANCE_BACKUP_MARKER).as_deref() == Some("1")
}

/// Apply only the two graphics options with a documented, direct performance
/// trade-off. Save their previous values in menu_style.ini for later restore.
pub(super) fn apply_performance_preset(s: &mut State) {
    let had_backup = performance_backup_available(s);
    let targets: Vec<(usize, &str, super::Pick)> = PERFORMANCE_SETTINGS
        .iter()
        .filter_map(|&(key, value)| {
            let index = s.opts.iter().position(|o| o.def.key == key)?;
            let opt = &s.opts[index];
            if opt.env.is_some() {
                return None;
            }
            Some((index, key, super::parse(opt.def, value)?))
        })
        .collect();

    if targets.is_empty() {
        s.menu.note = Some(larp_core::i18n::text("look.preset.performance.fixed").to_owned());
        return;
    }

    if !had_backup {
        for &(index, key, _) in &targets {
            let opt = &s.opts[index];
            let previous = opt.wanted.map_or_else(
                || "default".to_owned(),
                |i| opt.def.choices[i].text.to_owned(),
            );
            menu::set_value(s, &performance_backup_key(key), Some(&previous));
        }
        menu::set_value(s, PERFORMANCE_BACKUP_MARKER, Some("1"));
    }

    for (index, _, value) in targets {
        menu::change(s, index, value);
    }
    s.menu.note = Some(larp_core::i18n::text("look.preset.performance.applied").to_owned());
}

/// Restore the exact values captured before the first preset application.
pub(super) fn restore_performance_preset(s: &mut State) {
    if !performance_backup_available(s) {
        s.menu.note = Some(larp_core::i18n::text("look.preset.performance.no_backup").to_owned());
        return;
    }

    let previous: Vec<(usize, super::Pick)> = PERFORMANCE_SETTINGS
        .iter()
        .filter_map(|&(key, _)| {
            let value = menu::value(s, &performance_backup_key(key))?;
            let index = s.opts.iter().position(|o| o.def.key == key)?;
            Some((index, super::parse(s.opts[index].def, &value)?))
        })
        .collect();

    for (index, value) in previous {
        menu::change(s, index, value);
    }
    for &(key, _) in PERFORMANCE_SETTINGS {
        menu::set_value(s, &performance_backup_key(key), None);
    }
    menu::set_value(s, PERFORMANCE_BACKUP_MARKER, None);
    s.menu.note = Some(larp_core::i18n::text("look.preset.performance.restored").to_owned());
}

pub(super) fn toggle_performance_preset(s: &mut State) {
    if performance_backup_available(s) {
        restore_performance_preset(s);
    } else {
        apply_performance_preset(s);
    }
}

// ---------------------------------------------------------------- restart

/// Starts larp again with the same command line and ends this run. The
/// variables `larp run` set from the menu's file are left out, so the new
/// run reads that file again. False if the new run could not be started.
pub(super) fn restart() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let mut cmd = std::process::Command::new(exe);
    cmd.args(std::env::args_os().skip(1));
    for var in SET_BY_MENU.lock().unwrap_or_else(|e| e.into_inner()).iter() {
        cmd.env_remove(var);
    }
    match cmd.spawn() {
        Ok(_) => {
            println!("settings       menu: restarting");
            crate::modules::gameinput::shutdown();
            std::process::exit(0);
        }
        Err(e) => {
            println!("settings       menu: restart not started ({e})");
            false
        }
    }
}

// ------------------------------------------------------------ shader heap

/// NVIDIA's shader heap for larp.exe as read at the start: none if it
/// could not be read (no NVIDIA driver), else the profile's size in MiB
/// (none: the driver's default, 512).
static HEAP: Mutex<Option<Option<u32>>> = Mutex::new(None);

/// The shader heap as `larp run` read it at the start; said in the log, as
/// device-removed reports need it (the driver's 512 MiB default is a known
/// cause of 0x887A0005, #2925).
pub fn shader_heap_is(read: Option<Option<u32>>) {
    if let Some(line) = heap_line(read) {
        println!("nvidia         {line}");
    }
    *HEAP.lock().unwrap_or_else(|e| e.into_inner()) = read;
}

/// The log's line for the heap read at the start (`None`: no NVIDIA driver,
/// nothing to say).
fn heap_line(read: Option<Option<u32>>) -> Option<String> {
    Some(match read? {
        None => "shader heap: 512 MiB, the driver's default".to_owned(),
        Some(mb) => format!("shader heap: {mb} MiB, from the driver profile"),
    })
}

pub(super) fn heap() -> Option<Option<u32>> {
    *HEAP.lock().unwrap_or_else(|e| e.into_inner())
}

/// The sizes `larp nv-profile` sets.
pub(super) const HEAPS: [u32; 2] = [1024, 2048];

/// The heap's size asked of `larp nv-profile` in this run, if any.
static ASKED: Mutex<Option<u32>> = Mutex::new(None);

pub(super) fn asked() -> Option<u32> {
    *ASKED.lock().unwrap_or_else(|e| e.into_inner())
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteW(
        hwnd: *mut std::ffi::c_void,
        verb: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
    ) -> isize;
}

/// Runs `larp nv-profile --mb <mb>` as Administrator (Windows asks first)
/// for larp.exe and the title's executable. True if it was started.
pub(super) fn set_heap(mb: u32) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let mut params = format!("nv-profile --mb {mb}");
    // `larp run <title exe> ...`: the title's executable by its name.
    if let Some(title) = std::env::args().nth(2).as_deref().and_then(|a| std::path::Path::new(a).file_name().map(|n| n.to_string_lossy().into_owned()))
        && title.to_ascii_lowercase().ends_with(".exe")
    {
        params.push_str(&format!(" --exe \"{title}\""));
    }
    let wide = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (verb, file, params) = (wide("runas"), wide(&exe.to_string_lossy()), wide(&params));
    // SAFETY: zero-ended strings that live through the call; no window.
    let r = unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), params.as_ptr(), std::ptr::null(), 0) };
    let started = r > 32;
    if started {
        *ASKED.lock().unwrap_or_else(|e| e.into_inner()) = Some(mb);
    }
    println!("settings       menu: shader heap {mb} MiB {}", if started { "asked as Administrator" } else { "not asked (refused)" });
    started
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The heap's size reaches the log at the start (#2925), and nothing is
    /// said without an NVIDIA driver.
    #[test]
    fn heap_line_says_the_size_and_nothing_without_an_nvidia_driver() {
        assert_eq!(heap_line(None), None);
        assert_eq!(
            heap_line(Some(None)).as_deref(),
            Some("shader heap: 512 MiB, the driver's default")
        );
        assert_eq!(heap_line(Some(Some(2048))).as_deref(), Some("shader heap: 2048 MiB, from the driver profile"));
    }

    /// A start option toggled in a UTF-16 controls.ini (PowerShell 5's `>`)
    /// changes its line and keeps the others, instead of writing a file of
    /// that one line.
    #[test]
    fn a_toggle_in_a_utf16_controls_ini_keeps_its_other_lines() {
        let dir = std::env::temp_dir().join(format!("larp-extra-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let path = dir.join("controls.ini");
        let text = "jump = E\r\nkeyboard_driving = 0\r\nsensitivity = 2\r\n";
        let mut bytes = vec![0xFF, 0xFE];
        bytes.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
        std::fs::write(&path, bytes).expect("the file written");
        set_controls_value_at(&path, "keyboard_driving", "1").expect("written");
        let after = std::fs::read_to_string(&path).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            after,
            "jump = E\r\nkeyboard_driving = 1\r\nsensitivity = 2\r\n"
        );
    }

    /// A start option's row reads a UTF-16 controls.ini, and a first key
    /// after a UTF-8 byte order mark, as the game does: the value in the
    /// file, not the default.
    #[test]
    fn a_row_reads_its_value_from_a_utf16_or_bom_controls_ini() {
        let dir = std::env::temp_dir().join(format!("larp-extra-read16-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let wide = dir.join("wide.ini");
        let mut bytes = vec![0xFF, 0xFE];
        bytes.extend("jump = E\r\nsensitivity = 2\r\n".encode_utf16().flat_map(u16::to_le_bytes));
        std::fs::write(&wide, bytes).expect("the file written");
        let bom = dir.join("bom.ini");
        std::fs::write(&bom, "\u{FEFF}sensitivity = 1.5\r\njump = E\r\n").expect("the file written");
        let (from_wide, from_bom) = (controls_value_at(&wide, "sensitivity"), controls_value_at(&bom, "sensitivity"));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(from_wide.as_deref(), Some("2"));
        assert_eq!(from_bom.as_deref(), Some("1.5"));
    }

    /// A key on the first line of a controls.ini saved as UTF-8 with a byte
    /// order mark is changed in place, not written a second time at the end.
    #[test]
    fn a_toggle_of_the_first_key_after_a_bom_changes_that_line() {
        let dir = std::env::temp_dir().join(format!("larp-extra-bom-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let path = dir.join("controls.ini");
        std::fs::write(&path, "\u{FEFF}sensitivity = 2\r\njump = E\r\n").expect("the file written");
        set_controls_value_at(&path, "sensitivity", "3").expect("written");
        let after = std::fs::read_to_string(&path).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(after, "\u{FEFF}sensitivity = 3\r\njump = E\r\n");
    }

    /// A missing controls.ini is made with the one line; one that is there
    /// but cannot be read (here a folder by that name) is not written over.
    #[test]
    fn a_controls_ini_that_cannot_be_read_is_not_written_over() {
        let dir = std::env::temp_dir().join(format!("larp-extra-unread-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("folder.ini")).expect("a scratch folder");
        let missing = dir.join("missing.ini");
        set_controls_value_at(&missing, "keyboard_driving", "1").expect("made");
        let made = std::fs::read_to_string(&missing).unwrap_or_default();
        let refused = set_controls_value_at(&dir.join("folder.ini"), "keyboard_driving", "1");
        let still_a_folder = dir.join("folder.ini").is_dir();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(made, "keyboard_driving = 1\r\n");
        assert!(refused.is_err());
        assert!(still_a_folder);
    }

    #[test]
    fn performance_preset_only_uses_known_picture_settings() {
        for &(key, value) in PERFORMANCE_SETTINGS {
            let setting = larp_game::settings::SETTINGS
                .iter()
                .find(|setting| setting.key == key)
                .unwrap();
            assert_eq!(
                setting.page,
                larp_game::settings::Page::Picture,
                "{key} must remain a tested picture setting"
            );
            assert!(super::super::parse(setting, value).is_some(), "{key} must offer {value}");
        }
    }

    /// Alt+Enter keeps the mode it switched to in the menu's file, the way
    /// the menu's row does: borderless written, windowed (the default) taken
    /// out, and a switch to what is already kept writes nothing.
    #[test]
    fn alt_enter_keeps_the_display_mode_for_the_next_start() {
        if fixed(STARTS.iter().position(|o| o.key == "display_mode").expect("display_mode")) {
            return; // LARP_DISPLAY_MODE set where the tests run: the option is fixed
        }
        let dir = std::env::temp_dir().join(format!("larp-extra-alt-enter-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let mut s = State {
            path: dir.join("settings.ini"),
            file: super::super::file::File::parse(""),
            opts: Vec::new(),
            menu: super::super::menu::Menu::default(),
            manager: None,
            live: false,
            applied: false,
        };
        let kept = |s: &State| menu::value(s, "display_mode");
        alt_enter_switched(&mut s, true);
        let after_on = kept(&s);
        let file_on = std::fs::read_to_string(dir.join("menu_style.ini")).unwrap_or_default();
        alt_enter_switched(&mut s, true);
        let after_again = kept(&s);
        alt_enter_switched(&mut s, false);
        let after_off = kept(&s);
        let file_off = std::fs::read_to_string(dir.join("menu_style.ini")).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(after_on.as_deref(), Some("borderless"));
        assert!(file_on.contains("display_mode = borderless"), "{file_on:?}");
        assert_eq!(after_again.as_deref(), Some("borderless"));
        assert_eq!(after_off, None);
        assert!(!file_off.contains("display_mode"), "{file_off:?}");
    }

    #[test]
    fn a_controls_row_shows_the_value_the_game_reads() {
        // `crate::modules::gameinput::mouse` takes a key's last line, skips
        // empty values and a byte order mark; the row must show the same.
        let text = "\u{FEFF}sensitivity = 2\ninvert_y = 1\nINVERT_Y = 0\nwheel_invert = 1\nwheel_invert =\n";
        assert_eq!(controls_value_in(text, "sensitivity").as_deref(), Some("2"));
        assert_eq!(controls_value_in(text, "invert_y").as_deref(), Some("0"));
        assert_eq!(controls_value_in(text, "wheel_invert").as_deref(), Some("1"));
        assert_eq!(controls_value_in(text, "vehicle_auto_center"), None);
    }

    #[test]
    fn build_options_only_set_known_nondefault_values() {
        for row in STARTS.iter().filter(|row| row.key.starts_with("sm_")) {
            assert!(row.first.unwrap().starts_with("LARP_"));
            assert_eq!(build_choice(row, row.values[0].0, false), None);
            assert_eq!(build_choice(row, "bogus", false), None);
            for &(value, _) in &row.values[1..] {
                assert_eq!(build_choice(row, value, false), Some(value));
                assert_eq!(build_choice(row, value, true), None);
            }
        }
    }

    #[test]
    fn ultrawide_preserves_user_options_and_comments() {
        let dir = std::env::temp_dir().join(format!("scary-wide-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("uw-options.ini");
        std::fs::write(&path, "// my monitor\nres_x = 3440\nfov_scale = 1 // my camera\n").unwrap();
        wide_set(&path, "fov_scale", "1.2").unwrap();
        wide_set(&path, "hud_scale", "1.5").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("// my monitor") && text.contains("// my camera"));
        assert_eq!(wide_value(&text, "res_x").as_deref(), Some("3440"));
        assert_eq!(wide_value(&text, "fov_scale").as_deref(), Some("1.2"));
        assert_eq!(wide_value(&text, "hud_scale").as_deref(), Some("1.5"));
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn every_start_option_has_a_default_first_and_distinct_values() {
        for o in STARTS {
            let mut seen: Vec<&str> = Vec::new();
            for (v, _) in o.values {
                assert!(!seen.contains(v), "{}: {v} twice", o.key);
                seen.push(v);
            }
        }
    }
}
