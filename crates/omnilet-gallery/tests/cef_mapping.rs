use omnilet_cef::osr::{
    OsrKey, OsrModifiers, OsrMouseButton, map_ime_commit, map_ime_preedit, map_initialize_result,
    map_key_event, map_mouse_click, map_mouse_event,
};

#[test]
fn cef_key_mapping_printable_control_named_and_modifiers() {
    let printable = map_key_event(OsrKey::Char('a'), OsrModifiers::default()).expect("a");
    assert_eq!(printable.windows_key_code, 65);
    assert_eq!(printable.character, u16::from(b'a'));
    assert_eq!(printable.modifiers, 0);

    let shifted = map_key_event(
        OsrKey::Char('a'),
        OsrModifiers {
            shift: true,
            ..Default::default()
        },
    )
    .expect("shift a");
    assert_eq!(shifted.character, u16::from(b'A'));
    assert_eq!(shifted.modifiers, 2);

    let ctrl = map_key_event(
        OsrKey::Char('z'),
        OsrModifiers {
            control: true,
            ..Default::default()
        },
    )
    .expect("ctrl z");
    assert_eq!(ctrl.windows_key_code, 90);
    assert_eq!(ctrl.character, 0);
    assert_eq!(ctrl.modifiers, 4);

    for (key, code) in [
        (OsrKey::Enter, 0x0D),
        (OsrKey::Backspace, 0x08),
        (OsrKey::Delete, 0x2E),
        (OsrKey::Tab, 0x09),
        (OsrKey::Escape, 0x1B),
        (OsrKey::Left, 0x25),
        (OsrKey::Right, 0x27),
        (OsrKey::Up, 0x26),
        (OsrKey::Down, 0x28),
        (OsrKey::Home, 0x24),
        (OsrKey::End, 0x23),
    ] {
        let mapped = map_key_event(
            key,
            OsrModifiers {
                shift: true,
                control: false,
                alt: false,
            },
        )
        .expect("named key");
        assert_eq!(mapped.windows_key_code, code);
        assert_eq!(mapped.character, 0);
        assert_eq!(mapped.modifiers, 2);
    }
    assert!(map_key_event(OsrKey::Char('\u{0007}'), OsrModifiers::default()).is_err());
    assert!(map_key_event(OsrKey::Char('中'), OsrModifiers::default()).is_err());
}

#[test]
fn cef_mouse_mapping_validates_bounds_and_click_flags() {
    let move_ev = map_mouse_event(
        100,
        200,
        OsrModifiers {
            shift: true,
            control: false,
            alt: true,
        },
    )
    .expect("mouse");
    assert_eq!((move_ev.x, move_ev.y), (100, 200));
    assert_eq!(move_ev.modifiers, 2 | 8);
    assert!(map_mouse_event(-1, 0, OsrModifiers::default()).is_err());
    assert!(map_mouse_event(0, -1, OsrModifiers::default()).is_err());
    assert!(map_mouse_event(8193, 0, OsrModifiers::default()).is_err());
    assert!(map_mouse_event(i32::MAX, i32::MAX, OsrModifiers::default()).is_err());
    assert_eq!(map_mouse_click(OsrMouseButton::Left, true).mouse_up, 0);
    assert_eq!(map_mouse_click(OsrMouseButton::Left, false).mouse_up, 1);
    assert_eq!(map_mouse_click(OsrMouseButton::Middle, true).button, OsrMouseButton::Middle);
    assert_eq!(map_mouse_click(OsrMouseButton::Right, false).button, OsrMouseButton::Right);
}

#[test]
fn cef_ime_preedit_commit_and_boot_failure_mapping() {
    let spec = map_ime_preedit("ni你", Some(2)).expect("preedit");
    assert_eq!(spec.text, "ni你");
    assert_eq!(spec.selection_from, 2);
    assert_eq!(spec.selection_to, 2);
    assert_eq!(spec.underline_to, 3);
    let at_end = map_ime_preedit("你", None).expect("end cursor");
    assert_eq!(at_end.selection_from, 1);
    assert!(map_ime_preedit("", None).is_err());
    assert!(map_ime_preedit("ni", Some(3)).is_err());
    assert!(map_ime_preedit("a\0b", None).is_err());
    assert_eq!(map_ime_commit("你好").expect("commit"), "你好");
    assert!(map_ime_commit("").is_err());

    assert!(map_initialize_result(1).is_ok());
    assert!(map_initialize_result(0).is_err());
    assert!(map_initialize_result(-1).is_err());
}
