use omnilet_displaylist::{Color, DisplayList, Op, Rect, encode};
use omnilet_hmi_render::renderer::{HeadlessRenderer, HeadlessSurface};
use omnilet_render::{
    DamageRect, DamageReport, RenderCommands, RenderError, Renderer, SurfaceHandle, SurfaceSize,
};

fn list_of(width: u32, height: u32) -> DisplayList {
    DisplayList {
        width,
        height,
        ops: vec![
            Op::Clear { color: Color { r: 0, g: 0, b: 0, a: 255 } },
            Op::FillRect {
                rect: Rect { x: 0.0, y: 0.0, width: width as f32, height: height as f32 },
                color: Color { r: 255, g: 255, b: 255, a: 255 },
            },
        ],
    }
}

fn attached(width: u32, height: u32) -> HeadlessRenderer {
    let mut r = HeadlessRenderer::new();
    r.attach(SurfaceHandle(Box::new(HeadlessSurface { width, height }))).expect("attach");
    r
}

#[test]
fn resize_before_attach_fails() {
    let mut r = HeadlessRenderer::new();
    let error = r.resize(SurfaceSize { width: 8, height: 8 });
    assert!(matches!(error, Err(RenderError::AttachFailed("attach before resize"))));
}

#[test]
fn resize_rejects_invalid_dimensions() {
    let mut r = attached(16, 16);
    for size in [SurfaceSize { width: 0, height: 16 }, SurfaceSize { width: 16, height: 0 }] {
        assert!(matches!(
            r.resize(size),
            Err(RenderError::AttachFailed("invalid surface size"))
        ));
    }
    let oversized = SurfaceSize { width: omnilet_displaylist::MAX_DIMENSION + 1, height: 16 };
    assert!(matches!(
        r.resize(oversized),
        Err(RenderError::AttachFailed("invalid surface size"))
    ));
}

#[test]
fn resize_clears_frame_and_rejects_old_dimensions() {
    let mut r = attached(16, 16);
    let old_bytes = encode(&list_of(16, 16)).expect("encode old");
    r.submit(RenderCommands { payload: &old_bytes }).expect("submit old");
    assert!(r.frame().is_some());
    r.resize(SurfaceSize { width: 24, height: 16 }).expect("resize");
    assert!(r.frame().is_none());
    assert!(matches!(
        r.submit(RenderCommands { payload: &old_bytes }),
        Err(RenderError::CommandsRejected(_))
    ));
    let new_bytes = encode(&list_of(24, 16)).expect("encode new");
    r.submit(RenderCommands { payload: &new_bytes }).expect("submit new");
    let frame = r.frame().expect("new frame");
    assert_eq!((frame.width, frame.height), (24, 16));
}

#[test]
fn detach_blocks_submit_until_reattach() {
    let mut r = attached(16, 16);
    let bytes = encode(&list_of(16, 16)).expect("encode");
    r.submit(RenderCommands { payload: &bytes }).expect("submit");
    r.detach().expect("detach");
    assert!(r.frame().is_none());
    r.detach().expect("idempotent detach");
    assert!(matches!(
        r.submit(RenderCommands { payload: &bytes }),
        Err(RenderError::AttachFailed(_))
    ));
    r.attach(SurfaceHandle(Box::new(HeadlessSurface { width: 16, height: 16 }))).expect("reattach");
    r.submit(RenderCommands { payload: &bytes }).expect("submit after reattach");
}

#[test]
fn device_lost_clears_frame_but_allows_next_submit() {
    let mut r = attached(16, 16);
    let bytes = encode(&list_of(16, 16)).expect("encode");
    r.submit(RenderCommands { payload: &bytes }).expect("submit");
    assert!(r.frame().is_some());
    r.device_lost().expect("device lost");
    assert!(r.frame().is_none());
    r.submit(RenderCommands { payload: &bytes }).expect("submit after device lost");
    assert!(r.frame().is_some());
}

#[test]
fn damage_rects_are_replaced_in_order_and_clear_full_redraw() {
    let mut r = attached(16, 16);
    r.report_damage(DamageReport { full_redraw: true });
    let first = [
        DamageRect { x: 1, y: 2, width: 3, height: 4 },
        DamageRect { x: 5, y: 6, width: 7, height: 8 },
    ];
    r.report_damage_rects(&first);
    assert_eq!(r.damage_rects(), &first);
    assert!(!r.full_redraw());
    let second = [DamageRect { x: 9, y: 10, width: 11, height: 12 }];
    r.report_damage_rects(&second);
    assert_eq!(r.damage_rects(), &second);
}

#[test]
fn full_redraw_clears_partial_rects() {
    let mut r = attached(16, 16);
    r.report_damage_rects(&[DamageRect { x: 1, y: 2, width: 3, height: 4 }]);
    r.report_damage(DamageReport { full_redraw: true });
    assert!(r.full_redraw());
    assert!(r.damage_rects().is_empty());
}

#[test]
fn zero_size_damage_rects_are_preserved() {
    let mut r = attached(16, 16);
    let zero = [DamageRect { x: 4, y: 5, width: 0, height: 0 }];
    r.report_damage_rects(&zero);
    assert_eq!(r.damage_rects(), &zero);
}

#[test]
fn surface_error_variants_are_additive() {
    let lost = RenderError::SurfaceLost;
    let outdated = RenderError::SurfaceOutdated;
    assert!(matches!(lost, RenderError::SurfaceLost));
    assert!(matches!(outdated, RenderError::SurfaceOutdated));
    assert!(matches!(
        RenderError::AttachFailed("x"),
        RenderError::AttachFailed("x")
    ));
    assert!(matches!(
        RenderError::CommandsRejected("y"),
        RenderError::CommandsRejected("y")
    ));
}

#[test]
fn report_damage_full_redraw_is_unchanged() {
    let mut r = attached(16, 16);
    r.report_damage(DamageReport { full_redraw: true });
    assert!(r.full_redraw());
    r.report_damage(DamageReport { full_redraw: false });
    assert!(!r.full_redraw());
}
