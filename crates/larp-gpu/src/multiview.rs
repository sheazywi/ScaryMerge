//! The view being drawn (`LARP_MULTIVIEW=1`, branch `vr-multiview`). A translated vertex
//! program ends with its clip position changed by five floats the host sets
//! (`larp_shader::emit::USER_VIEW`): `x' = ax * x + bx * w + cx`, `y' = ay * y + by * w`.
//! The identity, `(1, 0, 0, 1, 0)`, leaves every position as the title wrote it.
//!
//! This is a general "draw the frame as another view" feature: nothing here knows what a
//! headset is. It holds the numbers of one view; a plugin sets them (through a C interface
//! added in a later phase), and every draw reads them when it binds.

use std::sync::atomic::{AtomicU32, Ordering};

/// The identity: `ax, bx, cx, ay, by`.
const IDENTITY: [f32; 5] = [1.0, 0.0, 0.0, 1.0, 0.0];

static WORDS: [AtomicU32; 5] = [
    AtomicU32::new(IDENTITY[0].to_bits()),
    AtomicU32::new(IDENTITY[1].to_bits()),
    AtomicU32::new(IDENTITY[2].to_bits()),
    AtomicU32::new(IDENTITY[3].to_bits()),
    AtomicU32::new(IDENTITY[4].to_bits()),
];

/// Dword `k` (0 to 4) of the view's numbers, as the bits of a float: what a draw binds.
pub(crate) fn word(k: u32) -> u32 {
    watch_file();
    WORDS.get(k as usize).map_or(0, |w| w.load(Ordering::Relaxed))
}

/// For trying a view by hand (phase 3 of the plan): the file named by `LARP_MULTIVIEW_FILE`
/// (default `multiview.txt` in the working folder) holds five numbers, `ax bx cx ay by`, and is
/// read again every second; no file, or one that does not parse, leaves the view as it is. Started
/// by the first draw that binds a view number.
fn watch_file() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let path = std::env::var_os("LARP_MULTIVIEW_FILE").map_or_else(|| std::path::PathBuf::from("multiview.txt"), Into::into);
        let spawned = std::thread::Builder::new().name("larp-multiview".into()).spawn(move || {
            let mut last = String::new();
            loop {
                if let Ok(text) = std::fs::read_to_string(&path)
                    && text != last
                {
                    let numbers: Vec<f32> = text.split_whitespace().filter_map(|t| t.parse().ok()).collect();
                    if let Ok(view) = <[f32; 5]>::try_from(numbers) {
                        set_view(view);
                        tracing::info!(?view, "multiview: the view numbers set from the file");
                    } else {
                        tracing::warn!("multiview: the file does not hold five numbers; the view is as it was");
                    }
                    last = text;
                }
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        });
        if let Err(e) = spawned {
            tracing::warn!(error = %e, "multiview: the file watcher was not started");
        }
    });
}

/// Sets the view's numbers (`ax, bx, cx, ay, by`) for the draws bound from now on.
pub fn set_view(view: [f32; 5]) {
    for (w, v) in WORDS.iter().zip(view) {
        w.store(v.to_bits(), Ordering::Relaxed);
    }
}

/// Back to the identity.
pub fn reset_view() {
    set_view(IDENTITY);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_as_the_identity_and_resets_to_it() {
        reset_view();
        assert_eq!((0..5).map(|k| f32::from_bits(word(k))).collect::<Vec<_>>(), IDENTITY);
        set_view([2.0, 0.5, -0.25, 3.0, 0.125]);
        assert_eq!(f32::from_bits(word(2)), -0.25);
        reset_view();
        assert_eq!(f32::from_bits(word(0)), 1.0);
        assert_eq!(word(9), 0);
    }
}
