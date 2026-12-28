use super::input_map::{
    OSR_EVENTFLAG_CONTROL_DOWN, OSR_EVENTFLAG_SHIFT_DOWN, OsrKey, OsrModifiers, OsrMouseButton,
    map_ime_commit, map_ime_preedit, map_key_event, map_mouse_click, map_mouse_event,
};
use super::*;

#[test]
fn osr_frame_bgra_to_rgba_conversion_is_exact() {
    let bytes = vec![1u8, 2, 3, 4, 5, 6, 7, 8];
    assert_eq!(bgra_to_rgba(2, 1, &bytes), Some(vec![3, 2, 1, 4, 7, 6, 5, 8]));
    assert_eq!(bgra_to_rgba(1, 1, &bytes), None);
    assert_eq!(bgra_to_rgba(0, 1, &bytes), None);
    assert_eq!(bgra_to_rgba(-1, 1, &bytes), None);
    assert_eq!(bgra_to_rgba(2, 1, &bytes[..7]), None);
    assert_eq!(bgra_to_rgba(100_000, 100_000, &bytes), None);
    let frame = OsrFrame {
        width: 1,
        height: 1,
        rgba: vec![9, 8, 7, 6],
    };
    assert_eq!(frame.len(), 4);
}

#[test]
fn osr_input_mapping_covers_mouse_key_modifiers_and_ime_bounds() {
    let m = map_mouse_event(10, 20, OsrModifiers::default()).expect("mouse");
    assert_eq!((m.x, m.y), (10, 20));
    assert_eq!(m.modifiers, 0);
    let m = map_mouse_event(10, 20, OsrModifiers { shift: true, control: true, alt: false }).expect("mods");
    assert_eq!(m.modifiers, OSR_EVENTFLAG_SHIFT_DOWN | OSR_EVENTFLAG_CONTROL_DOWN);
    assert!(map_mouse_event(-1, 0, OsrModifiers::default()).is_err());
    assert!(map_mouse_event(0, 9000, OsrModifiers::default()).is_err());
    assert!(map_mouse_event(i32::MAX, 0, OsrModifiers::default()).is_err());
    assert_eq!(map_mouse_click(OsrMouseButton::Left, true).mouse_up, 0);
    assert_eq!(map_mouse_click(OsrMouseButton::Left, false).mouse_up, 1);

    let printable = map_key_event(OsrKey::Char('a'), OsrModifiers::default()).expect("a");
    assert_eq!(printable.windows_key_code, i32::from(b'A'));
    assert_eq!(printable.character, u16::from(b'a'));
    let shifted = map_key_event(
        OsrKey::Char('a'),
        OsrModifiers { shift: true, ..Default::default() },
    )
    .expect("A");
    assert_eq!(shifted.character, u16::from(b'A'));
    assert_eq!(shifted.modifiers, OSR_EVENTFLAG_SHIFT_DOWN);
    let ctrl = map_key_event(
        OsrKey::Char('c'),
        OsrModifiers { control: true, ..Default::default() },
    )
    .expect("ctrl c");
    assert_eq!(ctrl.character, 0);
    let named = map_key_event(
        OsrKey::Enter,
        OsrModifiers { shift: true, ..Default::default() },
    )
    .expect("enter");
    assert_eq!(named.windows_key_code, 0x0D);
    assert_eq!(named.character, 0);
    assert_eq!(named.modifiers, OSR_EVENTFLAG_SHIFT_DOWN);
    assert!(map_key_event(OsrKey::Char('\u{0007}'), OsrModifiers::default()).is_err());
    assert!(map_key_event(OsrKey::Char('中'), OsrModifiers::default()).is_err());

    let preedit = map_ime_preedit("你a", Some(1)).expect("preedit");
    assert_eq!(preedit.selection_from, 1);
    assert_eq!(preedit.selection_to, 1);
    assert_eq!(preedit.underline_from, 0);
    assert_eq!(preedit.underline_to, 2);
    let astral = map_ime_preedit("a\u{1F600}", None).expect("astral");
    assert_eq!(astral.selection_from, 3);
    assert_eq!(astral.underline_to, 3);
    assert!(map_ime_preedit("", None).is_err());
    assert!(map_ime_preedit("abc", Some(4)).is_err());
    assert!(map_ime_preedit("a\0b", None).is_err());
    assert_eq!(map_ime_commit("你a").expect("commit"), "你a");
    assert!(map_ime_commit("").is_err());
    assert!(map_ime_commit("a\0").is_err());
}

#[test]
fn osr_boot_maps_return_code_without_panic() {
    assert!(map_initialize_result(1).is_ok());
    let err = map_initialize_result(0).expect_err("boot failure maps");
    assert!(format!("{err}").contains("cef initialize failed"));
    assert!(map_initialize_result(-1).is_err());
}
