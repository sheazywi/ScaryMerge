//! The pause menu's "Exit Game" (build 1.0.2.1; larpcity/larp #613 by
//! muhammed-aksoy, GPL-3.0-or-later). Off by default: the settings'
//! `exit_game` (its menu row, read at the start) or `LARP_EXIT_GAME=1`.
//!
//! The title's interface has a whole quit path: the Game page's Exit item, a
//! "Quit Game" warning, then a `StateDispatchScriptEvent` that sends the
//! scripts `EXIT_GAME`. A console has nowhere to quit to, so there the scripts
//! load the last save again. Here the event ends the title the way the
//! window's close button does (`lifecycle::end_title`: suspended, the pipeline
//! cache saved, then the process ends), and the scripts never get it.
//!
//! How: that state's enter function hands the state's hash to the script event
//! manager, and [`crate::scriptevents`] holds its slot for every module that
//! wants an event. Ours is registered there: it ends the title for `EXIT_GAME`,
//! and every other event (Store, Photo Mode, New Game) reaches the title.
//!
//! The item itself shows only while `pause_menu.DataProvider.ExitGameVisible`
//! is true, which a console build never sets. That binding is text in the
//! pause menu's interface file (`pause_menu/screens/root/pause_menu_main`),
//! which the title reads through DirectStorage: when an inflated read holds
//! the Exit item's binding exactly as the file has it (the length-prefixed
//! path, then `PREFAB_List_Item_Exit`), [`patch_inflated`] makes it bind to
//! `SavingAvailable` (as long a name), so the item shows whenever the game can
//! be saved, as Save does. Those 15 bytes in memory are all that changes, and
//! only once the slot is ours.

use std::sync::atomic::{AtomicBool, Ordering};

/// The BLAKE3 of game build 1.0.2.1's image, whose addresses these are.
const BUILD_1_0_2_1: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
/// joaat("EXIT_GAME").
const EXIT_GAME: u32 = 0xF352_993A;
/// The Exit item's binding as the interface file holds it: a string (`fd ff`,
/// length with its NUL), the item's other fields, then the item's name.
const EXIT_BINDING: &[u8] = b"\xfd\xff\x28\x00\x00\x00pause_menu.DataProvider.ExitGameVisible\x00\
\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\x0e\x00\x00\x00\x00\x00\x00\x00\
\xfd\xff\x16\x00\x00\x00PREFAB_List_Item_Exit";
/// Where `ExitGameVisible` starts in it, and what it becomes.
const NAME_AT: usize = 6 + "pause_menu.DataProvider.".len();
const BOUND_TO: &[u8; 15] = b"SavingAvailable";
/// The largest inflated read looked at: the title reads its archives' files
/// in chunks of 64 KiB.
const LOOKED_AT: usize = 0x1_0000;

/// Our receiver is registered: the item may be shown.
static ON: AtomicBool = AtomicBool::new(false);

/// `LARP_EXIT_GAME` (`1`/`on`, `0`/`off`), else the settings' `exit_game`; off by default.
fn wanted() -> bool {
    let text = std::env::var("LARP_EXIT_GAME").ok().or_else(|| crate::settings::chosen("exit_game").map(str::to_owned));
    matches!(text.as_deref().map(|t| t.trim().to_ascii_lowercase()).as_deref(), Some("1" | "on" | "true" | "yes"))
}

/// The receiver: ends the title for `EXIT_GAME`; every other event is left.
fn takes_event(hash: u32) -> bool {
    if hash != EXIT_GAME {
        return false;
    }
    tracing::info!("pause menu: Exit Game chosen; ending the title as its window's close button does");
    crate::modules::lifecycle::end_title("Exit Game in the pause menu", Box::new(|| {}));
    true
}

/// Registers with the shared script-event hook when asked for and the image is
/// build 1.0.2.1 (`blake3_hex`). Call after [`crate::scriptevents::install`].
pub fn install(blake3_hex: &str) {
    if !wanted() {
        return;
    }
    if blake3_hex != BUILD_1_0_2_1 {
        tracing::warn!("pause menu: Exit Game is for game build 1.0.2.1 only; left to the title");
        return;
    }
    if !crate::scriptevents::installed() {
        tracing::warn!("pause menu: the script event hook is not placed; Exit Game is left to the title");
        return;
    }
    crate::scriptevents::register(takes_event);
    ON.store(true, Ordering::Release);
    tracing::info!("pause menu: Exit Game ends the title (exit_game)");
}

/// Makes the Exit item bind to `SavingAvailable` when `out`, an inflated
/// DirectStorage read, holds its binding exactly as the interface file does.
pub fn patch_inflated(out: &mut [u8]) {
    if !ON.load(Ordering::Relaxed) {
        return;
    }
    if bind_exit(out) {
        tracing::info!("pause menu: the Game page shows its Exit item (ExitGameVisible bound to SavingAvailable)");
    }
}

/// The rewrite of [`patch_inflated`]; whether the binding was found.
fn bind_exit(out: &mut [u8]) -> bool {
    if out.len() < EXIT_BINDING.len() || out.len() > LOOKED_AT {
        return false;
    }
    let Some(at) = out.windows(EXIT_BINDING.len()).position(|w| w == EXIT_BINDING) else {
        return false;
    };
    out[at + NAME_AT..][..BOUND_TO.len()].copy_from_slice(BOUND_TO);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_exit_binding_is_rewritten_in_place_and_nothing_else() {
        let mut read = b"head".to_vec();
        read.extend_from_slice(EXIT_BINDING);
        read.extend_from_slice(b"tail");
        let before = read.clone();
        assert!(bind_exit(&mut read));
        assert_eq!(read.len(), before.len());
        let name = 4 + NAME_AT;
        assert_eq!(&read[name..name + 15], BOUND_TO);
        assert_eq!(read[..name], before[..name]);
        assert_eq!(read[name + 15..], before[name + 15..]);
        // Already rewritten, or another file: left alone.
        assert!(!bind_exit(&mut read));
        assert!(!bind_exit(&mut b"nothing to see".to_vec()));
    }

    #[test]
    fn the_name_it_becomes_is_as_long() {
        assert_eq!(BOUND_TO.len(), "ExitGameVisible".len());
        assert_eq!(&EXIT_BINDING[NAME_AT..NAME_AT + 15], b"ExitGameVisible");
    }
}
