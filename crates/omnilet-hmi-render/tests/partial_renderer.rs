use omnilet_displaylist::{Color, DisplayList, NodeRole, Op, Rect, encode};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::{
    FrameMode, HeadlessRenderer, HeadlessSurface, plan_damage, rasterize_with_fonts,
};
use omnilet_render::{
    DamageRect, DamageReport, RenderCommands, RenderError, Renderer, SurfaceHandle, SurfaceSize,
};

fn r(x: i32, y: i32, width: u32, height: u32) -> DamageRect {
    DamageRect { x, y, width, height }
}

fn list_with_text(text: &str) -> DisplayList {
    DisplayList {
        width: 96,
        height: 32,
        ops: vec![
            Op::Clear { color: Color { r: 255, g: 255, b: 255, a: 255 } },
            Op::FillRect {
                rect: Rect { x: 0.0, y: 0.0, width: 96.0, height: 32.0 },
                color: Color { r: 240, g: 240, b: 240, a: 255 },
            },
            Op::PushNode { id: 1, role: NodeRole::Text },
            Op::DrawTextV3 {
                rect: Rect { x: 8.0, y: 8.0, width: 80.0, height: 16.0 },
                color: Color { r: 0, g: 0, b: 0, a: 255 },
                font_size: 14.0,
                font: "default".into(),
                text: text.into(),
            },
            Op::PopNode,
        ],
    }
}

fn payload(list: &DisplayList) -> Vec<u8> {
    encode(list).expect("encode list")
}

fn attached() -> HeadlessRenderer {
    let mut renderer = HeadlessRenderer::new();
    renderer
        .attach(SurfaceHandle(Box::new(HeadlessSurface { width: 96, height: 32 })))
        .expect("attach");
    renderer
}

fn submit(renderer: &mut HeadlessRenderer, bytes: &[u8]) -> Result<(), RenderError> {
    renderer.submit(RenderCommands { payload: bytes })
}

fn full_render(list: &DisplayList) -> omnilet_hmi_render::renderer::Frame {
    rasterize_with_fonts(list, &FontRegistry::new()).expect("full render")
}

#[test]
fn headless_partial_submit_matches_full_and_updates_stats() {
    let list_a = list_with_text("HMI 1");
    let list_b = list_with_text("HMI 2");
    let bytes_a = payload(&list_a);
    let bytes_b = payload(&list_b);
    let mut renderer = attached();

    renderer.report_damage(DamageReport { full_redraw: true });
    submit(&mut renderer, &bytes_a).expect("submit a");
    let stats = renderer.stats();
    assert_eq!((stats.full, stats.partial, stats.empty, stats.uploaded_bytes), (1, 0, 0, 0));
    assert_eq!(renderer.last_mode(), Some(FrameMode::Full));
    assert_eq!(renderer.frame().expect("frame a").rgba, full_render(&list_a).rgba);

    renderer.report_damage_rects(&[r(8, 8, 80, 16)]);
    renderer.report_damage(DamageReport { full_redraw: false });
    submit(&mut renderer, &bytes_b).expect("submit b");
    let stats = renderer.stats();
    assert_eq!((stats.full, stats.partial, stats.empty, stats.uploaded_bytes), (1, 1, 0, 0));
    assert_eq!(renderer.last_mode(), Some(FrameMode::Partial));
    let expected = full_render(&list_b);
    let frame = renderer.frame().expect("frame b");
    assert_eq!(frame.rgba, expected.rgba);
    assert_eq!(frame.png, expected.png);
}

#[test]
fn headless_report_damage_state_machine_matches_rules() {
    let list_a = list_with_text("HMI 1");
    let list_b = list_with_text("HMI 2");
    let bytes_a = payload(&list_a);
    let bytes_b = payload(&list_b);
    let mut renderer = attached();
    renderer.report_damage(DamageReport { full_redraw: true });
    submit(&mut renderer, &bytes_a).expect("initial");

    renderer.report_damage(DamageReport { full_redraw: false });
    submit(&mut renderer, &bytes_b).expect("no hint");
    assert_eq!(renderer.last_mode(), Some(FrameMode::Full));
    assert_eq!(renderer.stats().full, 2);

    renderer.report_damage_rects(&[r(8, 8, 80, 16)]);
    assert_eq!(renderer.damage_rects(), &[r(8, 8, 80, 16)]);
    assert!(!renderer.full_redraw());
    submit(&mut renderer, &bytes_a).expect("hint alone");
    assert_eq!(renderer.last_mode(), Some(FrameMode::Partial));
    assert_eq!(renderer.stats().partial, 1);

    renderer.report_damage_rects(&[r(8, 8, 80, 16)]);
    renderer.report_damage(DamageReport { full_redraw: true });
    assert!(renderer.damage_rects().is_empty());
    submit(&mut renderer, &bytes_b).expect("full clears hint");
    assert_eq!(renderer.last_mode(), Some(FrameMode::Full));
    assert_eq!(renderer.stats().full, 3);

    renderer.report_damage_rects(&[r(0, 0, 96, 32)]);
    renderer.report_damage_rects(&[r(8, 8, 80, 16)]);
    assert_eq!(renderer.damage_rects(), &[r(8, 8, 80, 16)]);
    submit(&mut renderer, &bytes_a).expect("replaced hint");
    assert_eq!(renderer.last_mode(), Some(FrameMode::Partial));
    assert_eq!(renderer.stats().partial, 2);

    let before = renderer.frame().cloned();
    renderer.report_damage_rects(&[]);
    renderer.report_damage(DamageReport { full_redraw: false });
    submit(&mut renderer, &bytes_b).expect("empty hint");
    assert_eq!(renderer.last_mode(), Some(FrameMode::Empty));
    assert_eq!(renderer.stats().empty, 1);
    assert_eq!(renderer.frame(), before.as_ref());

    renderer.report_damage_rects(&[r(8, 8, 80, 16)]);
    assert!(submit(&mut renderer, b"not-a-display-list").is_err());
    let after_failed = renderer.stats();
    submit(&mut renderer, &bytes_b).expect("next submit after failed attempt");
    assert_eq!(renderer.last_mode(), Some(FrameMode::Full));
    assert_eq!(renderer.stats().full, after_failed.full + 1);
}

#[test]
fn headless_invalid_damage_falls_back_to_full_and_consumes_hint() {
    let list_a = list_with_text("HMI 1");
    let list_b = list_with_text("HMI 2");
    let bytes_a = payload(&list_a);
    let bytes_b = payload(&list_b);
    let mut renderer = attached();
    renderer.report_damage(DamageReport { full_redraw: true });
    submit(&mut renderer, &bytes_a).expect("initial");

    renderer.report_damage_rects(&[r(90, 30, 10, 4)]);
    renderer.report_damage(DamageReport { full_redraw: false });
    submit(&mut renderer, &bytes_b).expect("invalid hint falls back");
    assert_eq!(renderer.last_mode(), Some(FrameMode::Full));
    assert_eq!(renderer.stats().full, 2);
    assert_eq!(renderer.frame().expect("frame").rgba, full_render(&list_b).rgba);

    renderer.report_damage_rects(&[r(8, 8, 80, 16)]);
    renderer.report_damage(DamageReport { full_redraw: false });
    let wrong = DisplayList { width: 8, height: 8, ops: vec![Op::Clear { color: Color { r: 0, g: 0, b: 0, a: 255 } }] };
    assert!(submit(&mut renderer, &payload(&wrong)).is_err());
    submit(&mut renderer, &bytes_a).expect("dimension error consumed hint");
    assert_eq!(renderer.last_mode(), Some(FrameMode::Full));
    assert_eq!(renderer.stats().full, 3);
}

#[test]
fn headless_lifecycle_resets_partial_state() {
    let list = list_with_text("HMI 1");
    let bytes = payload(&list);
    let mut renderer = attached();
    renderer.report_damage(DamageReport { full_redraw: true });
    submit(&mut renderer, &bytes).expect("initial");

    renderer.report_damage_rects(&[r(8, 8, 80, 16)]);
    renderer
        .resize(SurfaceSize { width: 96, height: 32 })
        .expect("resize clears frame");
    assert!(renderer.frame().is_none());
    submit(&mut renderer, &bytes).expect("submit after resize");
    assert_eq!(renderer.last_mode(), Some(FrameMode::Full));
    assert_eq!(renderer.stats().full, 2);

    renderer.report_damage_rects(&[r(8, 8, 80, 16)]);
    renderer.detach().expect("detach");
    renderer
        .attach(SurfaceHandle(Box::new(HeadlessSurface { width: 96, height: 32 })))
        .expect("reattach");
    submit(&mut renderer, &bytes).expect("submit after reattach");
    assert_eq!(renderer.last_mode(), Some(FrameMode::Full));
    assert_eq!(renderer.stats().full, 3);

    renderer.report_damage_rects(&[r(8, 8, 80, 16)]);
    renderer.device_lost().expect("device lost");
    submit(&mut renderer, &bytes).expect("submit after device lost");
    assert_eq!(renderer.last_mode(), Some(FrameMode::Full));
    assert_eq!(renderer.stats().full, 4);
}

#[test]
fn damage_plan_rules_are_exhaustive() {
    assert_eq!(
        plan_damage(false, false, Some(&[r(0, 0, 1, 1)]), 10, 10),
        (FrameMode::Full, vec![])
    );
    assert_eq!(
        plan_damage(true, true, Some(&[r(0, 0, 1, 1)]), 10, 10),
        (FrameMode::Full, vec![])
    );
    assert_eq!(plan_damage(true, false, None, 10, 10), (FrameMode::Full, vec![]));
    assert_eq!(
        plan_damage(true, false, Some(&[r(9, 9, 2, 2)]), 10, 10),
        (FrameMode::Full, vec![])
    );
    assert_eq!(
        plan_damage(true, false, Some(&[]), 10, 10),
        (FrameMode::Empty, vec![])
    );
    assert_eq!(
        plan_damage(true, false, Some(&[r(0, 0, 0, 0)]), 10, 10),
        (FrameMode::Empty, vec![])
    );
    assert_eq!(
        plan_damage(true, false, Some(&[r(2, 2, 3, 3), r(5, 5, 2, 2)]), 10, 10),
        (FrameMode::Partial, vec![r(2, 2, 5, 5)])
    );
}
