//! Which Alt+Enter switches the window ([`super::key_switches`]).

use std::time::Duration;

use super::{SET_BORDERLESS, key_switches};

#[test]
fn alt_enter_toggles_but_not_twice_within_a_second() {
    assert!(key_switches(false, false, None));
    assert!(key_switches(false, true, None));
    assert!(!key_switches(false, true, Some(Duration::from_millis(400))));
    assert!(!key_switches(false, false, Some(Duration::from_millis(400))));
    assert!(key_switches(false, true, Some(Duration::from_millis(1100))));
}

#[test]
fn the_start_request_only_makes_it_borderless() {
    assert!(key_switches(true, false, None));
    // Already borderless (the setting and the launcher both asked): stays.
    assert!(!key_switches(true, true, Some(Duration::from_secs(3))));
    // Not held back by a recent switch.
    assert!(key_switches(true, false, Some(Duration::ZERO)));
}

#[test]
fn the_marker_bit_is_not_a_keyboard_flag() {
    // Repeat count 0-15, scan code 16-23, extended 24, context 29, previous 30, transition 31.
    let keyboard: isize = 0xFFFF | (0xFF << 16) | (1 << 24) | (1 << 29) | (1 << 30) | (1 << 31);
    assert_eq!(keyboard & SET_BORDERLESS, 0);
}
