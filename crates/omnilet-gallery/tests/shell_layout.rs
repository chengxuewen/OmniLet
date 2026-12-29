mod common;

use omnilet_gallery::backend::{build_probe_table, platform_web_engine_entries};
use omnilet_gallery::presenter::render_window_frame;
use omnilet_gallery::shell::{
    AppMode, BACKEND_BUTTON, BODY_HEIGHT, BODY_WIDTH, ENGINE_BUTTON, ENGINE_OVERLAY_ENTRY_X,
    ENGINE_OVERLAY_PANEL_X, NATIVE_BUTTON, OVERLAY_ENTRY_HEIGHT, OVERLAY_ENTRY_WIDTH,
    OVERLAY_PANEL_WIDTH, OVERLAY_ROW_HEIGHT, OVERLAY_START_Y, Shell, ShellHit, TOP_BAR_HEIGHT,
    UiRect, WEB_BUTTON, WINDOW_HEIGHT, WINDOW_WIDTH,
};
use omnilet_hmi_render::font::FontRegistry;

fn test_shell() -> Shell {
    let entries = build_probe_table(Ok("vulkan-test".into()), Err("no gl".into()));
    Shell::new(entries)
}

fn pixel(frame: &[u8], x: u32, y: u32) -> [u8; 4] {
    let index = ((y * WINDOW_WIDTH + x) * 4) as usize;
    [
        frame[index],
        frame[index + 1],
        frame[index + 2],
        frame[index + 3],
    ]
}

#[test]
fn shell_topbar_geometry_and_hit_regions_are_exact() {
    let mut shell = test_shell();
    assert_eq!(shell.mode(), AppMode::Native);
    assert_eq!(shell.active_backend_id(), Some("vulkan"));
    assert_eq!(shell.active_backend_label(), "Vulkan");
    assert_eq!(WINDOW_WIDTH, 1024);
    assert_eq!(WINDOW_HEIGHT, 768);
    assert_eq!(TOP_BAR_HEIGHT, 56);
    assert_eq!(BODY_WIDTH, 1024);
    assert_eq!(BODY_HEIGHT, 712);
    assert_eq!(shell.hit_test(20.0, 20.0), ShellHit::NativeButton);
    assert_eq!(shell.hit_test(130.0, 20.0), ShellHit::WebButton);
    assert_eq!(shell.hit_test(240.0, 20.0), ShellHit::BackendButton);
    assert_eq!(shell.hit_test(5.0, 5.0), ShellHit::TopBar);
    assert_eq!(shell.hit_test(500.0, 56.0), ShellHit::Body);
    assert_eq!(shell.hit_test(500.0, 55.0), ShellHit::TopBar);
    assert!(NATIVE_BUTTON.contains(12.0, 8.0));
    assert!(WEB_BUTTON.contains(219.0, 47.0));
    assert!(!BACKEND_BUTTON.contains(448.0, 48.0));
    assert!(!shell.select_backend("metal"));
    assert_eq!(shell.active_backend_id(), Some("vulkan"));
    assert!(!shell.select_backend("gl"));
    assert!(!shell.select_backend("missing"));
    shell.set_overlay_open(true);
    assert_eq!(shell.hit_test(260.0, 70.0), ShellHit::BackendEntry(0));
    assert_eq!(
        shell.hit_test(260.0, f64::from(OVERLAY_START_Y + 44) + 5.0),
        ShellHit::BackendEntry(1)
    );
    assert_eq!(shell.hit_test(100.0, 300.0), ShellHit::OverlayOutside);
    assert_eq!(shell.hit_test(20.0, 20.0), ShellHit::NativeButton);
}

#[test]
fn shell_mode_switch_changes_selection_but_topbar_stays_native() {
    let mut shell = test_shell();
    let fonts = FontRegistry::new();
    let body = vec![0x11u8; (BODY_WIDTH * BODY_HEIGHT * 4) as usize];
    let native_frame = render_window_frame(&shell, &fonts, &body).expect("native compose");
    shell.set_mode(AppMode::Web);
    let web_frame = render_window_frame(&shell, &fonts, &body).expect("web compose");
    // Body region below the top bar is byte-identical to the active body in both modes.
    let top_bytes = (TOP_BAR_HEIGHT * WINDOW_WIDTH * 4) as usize;
    assert_eq!(&native_frame[top_bytes..], body.as_slice());
    assert_eq!(&web_frame[top_bytes..], body.as_slice());
    // Native button uses active blue #2563eb only in Native mode.
    let native_active = pixel(&native_frame, 20, 20);
    let native_inactive = pixel(&web_frame, 20, 20);
    assert_eq!([native_active[0], native_active[1], native_active[2]], [37, 99, 235]);
    assert_eq!(
        [native_inactive[0], native_inactive[1], native_inactive[2]],
        [55, 65, 81]
    );
    // Web button flips to active blue in Web mode.
    let web_active = pixel(&web_frame, 130, 20);
    assert_eq!([web_active[0], web_active[1], web_active[2]], [37, 99, 235]);
    assert_ne!(native_frame, web_frame);
}

#[test]
fn shell_hit_overlay_compose_is_bounded_to_panel_rect() {
    let mut shell = test_shell();
    let fonts = FontRegistry::new();
    let body = vec![0x22u8; (BODY_WIDTH * BODY_HEIGHT * 4) as usize];
    shell.set_overlay_open(true);
    let panel = shell.overlay_panel_rect().expect("panel rect");
    assert_eq!(panel.x, 228);
    assert_eq!(panel.y, 56);
    let frame = render_window_frame(&shell, &fonts, &body).expect("overlay compose");
    let row_bytes = WINDOW_WIDTH as usize * 4;
    // Inside the overlay panel, body bytes are replaced by shell overlay pixels.
    let inside_index = (60 * WINDOW_WIDTH + 250) as usize * 4;
    assert_ne!(&frame[inside_index..inside_index + 4], &[0x22, 0x22, 0x22, 0x22]);
    // Outside the panel, the body passes through unchanged.
    let outside_x = 50u32;
    let outside_index = ((60 * WINDOW_WIDTH + outside_x) as usize) * 4;
    assert_eq!(&frame[outside_index..outside_index + 4], &[0x22; 4]);
    // Far right beyond panel stays body too.
    let right_index = ((60 * WINDOW_WIDTH + 1000) as usize) * 4;
    assert_eq!(&frame[right_index..right_index + 4], &[0x22; 4]);
    // Last panel row stays inside bounds.
    let last_row = (panel.y as usize + panel.height as usize - 1) * row_bytes;
    assert!(last_row + row_bytes <= frame.len());
}

fn shell_with_engines() -> Shell {
    let mut shell = test_shell();
    shell.set_web_engines(platform_web_engine_entries(Ok(())));
    shell
}

#[test]
fn engine_button_rect_is_456_8_220_40() {
    assert_eq!(ENGINE_BUTTON, UiRect::new(456, 8, 220, 40));
    let shell = shell_with_engines();
    assert_eq!(shell.hit_test(460.0, 20.0), ShellHit::EngineButton);
    assert_eq!(shell.hit_test(675.0, 47.0), ShellHit::EngineButton);
    assert_ne!(shell.hit_test(455.0, 20.0), ShellHit::EngineButton);
    assert_ne!(shell.hit_test(676.0, 20.0), ShellHit::EngineButton);
    assert_ne!(shell.hit_test(500.0, 7.0), ShellHit::EngineButton);
}

#[test]
fn engine_overlay_rows_match_pinned_geometry() {
    let mut shell = shell_with_engines();
    shell.set_engine_overlay_open(true);
    let panel = shell.overlay_panel_rect().expect("engine panel");
    let entries = shell.web_engines().len();
    assert_eq!(panel.x, ENGINE_OVERLAY_PANEL_X);
    assert_eq!(panel.x, 456);
    assert_eq!(panel.y, 56);
    assert_eq!(panel.width, OVERLAY_PANEL_WIDTH);
    assert_eq!(panel.height, 16 + entries as u32 * OVERLAY_ROW_HEIGHT as u32);
    let row0 = shell.engine_overlay_entry_rect(0);
    assert_eq!(row0.x, ENGINE_OVERLAY_ENTRY_X);
    assert_eq!(row0.x, 464);
    assert_eq!(row0.y, OVERLAY_START_Y);
    assert_eq!(row0.width, OVERLAY_ENTRY_WIDTH);
    assert_eq!(row0.height, OVERLAY_ENTRY_HEIGHT);
    assert_eq!(shell.hit_test(470.0, 70.0), ShellHit::EngineEntry(0));
    if entries > 1 {
        let row1 = shell.engine_overlay_entry_rect(1);
        assert_eq!(row1.y, OVERLAY_START_Y + OVERLAY_ROW_HEIGHT);
        assert_eq!(
            shell.hit_test(470.0, f64::from(row1.y) + 5.0),
            ShellHit::EngineEntry(1)
        );
    }
    assert_eq!(shell.hit_test(100.0, 300.0), ShellHit::OverlayOutside);
    assert_eq!(shell.hit_test(10.0, 300.0), ShellHit::OverlayOutside);
}

#[test]
fn overlays_are_mutually_exclusive() {
    let mut shell = shell_with_engines();
    shell.set_overlay_open(true);
    assert!(shell.backend_overlay_open());
    assert!(!shell.engine_overlay_open());
    assert_eq!(shell.overlay_panel_rect().expect("backend panel").x, 228);
    assert_eq!(shell.hit_test(260.0, 70.0), ShellHit::BackendEntry(0));

    shell.set_engine_overlay_open(true);
    assert!(shell.engine_overlay_open());
    assert!(!shell.backend_overlay_open());
    assert_eq!(
        shell.overlay_panel_rect().expect("engine panel").x,
        ENGINE_OVERLAY_PANEL_X
    );
    assert_eq!(shell.hit_test(470.0, 70.0), ShellHit::EngineEntry(0));

    shell.set_overlay_open(true);
    assert!(shell.backend_overlay_open());
    assert!(!shell.engine_overlay_open());
    assert_eq!(shell.hit_test(260.0, 70.0), ShellHit::BackendEntry(0));

    shell.toggle_engine_overlay();
    assert!(shell.engine_overlay_open());
    assert!(!shell.backend_overlay_open());
    shell.toggle_engine_overlay();
    assert!(!shell.overlay_open());
}
