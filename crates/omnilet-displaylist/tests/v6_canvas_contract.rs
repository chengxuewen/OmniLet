use omnilet_displaylist::{
    CanvasPaint, Color, DisplayList, DisplayListError, FillRule, GradientStop, LineCap, LineJoin,
    NodeRole, Op, PathVerb, Rect, TextAlign, TextBaseline, VERSION_V5, VERSION_V6, decode, encode,
};

fn color(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color { r, g, b, a }
}

fn rect() -> Rect {
    Rect { x: 1.0, y: 2.0, width: 30.0, height: 20.0 }
}

fn path() -> Vec<PathVerb> {
    vec![
        PathVerb::MoveTo { x: 1.0, y: 2.0 },
        PathVerb::LineTo { x: 3.0, y: 4.0 },
        PathVerb::QuadTo { cx: 5.0, cy: 6.0, x: 7.0, y: 8.0 },
        PathVerb::CubicTo { c1x: 1.0, c1y: 2.0, c2x: 3.0, c2y: 4.0, x: 5.0, y: 6.0 },
        PathVerb::Close,
    ]
}

fn stops() -> Vec<GradientStop> {
    vec![
        GradientStop { offset: 0.0, color: color(255, 0, 0, 255) },
        GradientStop { offset: 0.5, color: color(0, 255, 0, 128) },
        GradientStop { offset: 1.0, color: color(0, 0, 255, 255) },
    ]
}

fn canvas_ops() -> Vec<Op> {
    vec![
        Op::CanvasPushState,
        Op::CanvasSetTransform { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 4.0, f: 5.0 },
        Op::CanvasClearRect { rect: rect() },
        Op::CanvasClipPath { rule: FillRule::EvenOdd, path: path() },
        Op::CanvasFillPath {
            rule: FillRule::NonZero,
            paint: CanvasPaint::Linear { x0: 0.0, y0: 0.0, x1: 10.0, y1: 20.0, stops: stops() },
            path: path(),
        },
        Op::CanvasStrokePath {
            paint: CanvasPaint::Radial { x0: 1.0, y0: 2.0, r0: 0.0, x1: 3.0, y1: 4.0, r1: 5.0, stops: stops() },
            width: 2.0,
            cap: LineCap::Round,
            join: LineJoin::Bevel,
            miter_limit: 4.0,
            dash: vec![3.0, 1.5],
            dash_offset: 0.5,
            path: path(),
        },
        Op::CanvasFillText {
            x: 10.0,
            y: 20.0,
            paint: CanvasPaint::Solid(color(255, 255, 255, 255)),
            font_size: 16.0,
            font: "default".into(),
            align: TextAlign::Center,
            baseline: TextBaseline::Middle,
            letter_spacing: 1.5,
            text: "HMI 万应".into(),
        },
        Op::CanvasStrokeText {
            x: 10.0,
            y: 20.0,
            paint: CanvasPaint::Solid(color(0, 0, 0, 255)),
            font_size: 16.0,
            font: "default-bold".into(),
            align: TextAlign::Right,
            baseline: TextBaseline::Top,
            letter_spacing: 0.0,
            stroke_width: 1.0,
            text: "Hello".into(),
        },
        Op::CanvasPopState,
    ]
}

#[test]
fn v6_canvas_ops_roundtrip_and_version_select() {
    let list = DisplayList { width: 100, height: 80, ops: canvas_ops() };
    let bytes = encode(&list).expect("encode");
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), VERSION_V6);
    let decoded = decode(&bytes).expect("decode");
    assert_eq!(decoded, list);
}

#[test]
fn blank_canvas_node_selects_v6_and_old_versions_reject_canvas_role() {
    let list = DisplayList {
        width: 16,
        height: 16,
        ops: vec![Op::PushNode { id: 1, role: NodeRole::Canvas }, Op::PopNode],
    };
    let bytes = encode(&list).expect("encode blank canvas");
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), VERSION_V6);
    assert_eq!(decode(&bytes).expect("decode"), list);

    let mut old = bytes.clone();
    old[4..6].copy_from_slice(&VERSION_V5.to_le_bytes());
    assert_eq!(decode(&old), Err(DisplayListError::InvalidRole(3)));
}

#[test]
fn old_versions_reject_v6_op_tags() {
    let list = DisplayList { width: 16, height: 16, ops: canvas_ops() };
    let bytes = encode(&list).expect("encode");
    let mut old = bytes.clone();
    old[4..6].copy_from_slice(&VERSION_V5.to_le_bytes());
    assert_eq!(decode(&old), Err(DisplayListError::InvalidOp(13)));
}

#[test]
fn invalid_canvas_payloads_are_rejected() {
    let base = |ops: Vec<Op>| DisplayList { width: 16, height: 16, ops };

    assert_eq!(
        encode(&base(vec![Op::CanvasPopState])),
        Err(DisplayListError::InvalidCanvasState)
    );
    assert_eq!(
        encode(&base(vec![Op::CanvasPushState])),
        Err(DisplayListError::InvalidCanvasState)
    );
    assert_eq!(
        encode(&base(vec![Op::CanvasFillPath {
            rule: FillRule::NonZero,
            paint: CanvasPaint::Solid(color(0, 0, 0, 255)),
            path: vec![],
        }])),
        Err(DisplayListError::InvalidPath)
    );
    assert_eq!(
        encode(&base(vec![Op::CanvasFillPath {
            rule: FillRule::NonZero,
            paint: CanvasPaint::Linear {
                x0: 0.0,
                y0: 0.0,
                x1: 1.0,
                y1: 1.0,
                stops: vec![GradientStop { offset: 0.0, color: color(0, 0, 0, 255) }],
            },
            path: path(),
        }])),
        Err(DisplayListError::InvalidPaint)
    );
    assert_eq!(
        encode(&base(vec![Op::CanvasStrokePath {
            paint: CanvasPaint::Solid(color(0, 0, 0, 255)),
            width: 1.0,
            cap: LineCap::Butt,
            join: LineJoin::Miter,
            miter_limit: 4.0,
            dash: vec![1.0, 0.0],
            dash_offset: 0.0,
            path: path(),
        }])),
        Err(DisplayListError::InvalidPaint)
    );
    assert_eq!(
        encode(&base(vec![Op::CanvasSetTransform {
            a: f32::NAN,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            e: 0.0,
            f: 0.0,
        }])),
        Err(DisplayListError::InvalidNumber)
    );
    let too_many = vec![PathVerb::Close; 4097];
    assert_eq!(
        encode(&base(vec![Op::CanvasClipPath { rule: FillRule::NonZero, path: too_many }])),
        Err(DisplayListError::InvalidPath)
    );
    assert_eq!(
        encode(&base(vec![Op::CanvasFillText {
            x: 0.0,
            y: 0.0,
            paint: CanvasPaint::Solid(color(0, 0, 0, 255)),
            font_size: 16.0,
            font: "bad font".into(),
            align: TextAlign::Left,
            baseline: TextBaseline::Alphabetic,
            letter_spacing: 0.0,
            text: "x".into(),
        }])),
        Err(DisplayListError::InvalidFontId)
    );
}

#[test]
fn canvas_wire_fixture_matches_ts_writer() {
    let list = DisplayList {
        width: 8,
        height: 8,
        ops: vec![
            Op::PushNode { id: 1, role: NodeRole::Canvas },
            Op::CanvasSetTransform { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 2.0, f: 3.0 },
            Op::CanvasClearRect { rect: Rect { x: 0.0, y: 0.0, width: 4.0, height: 4.0 } },
            Op::PopNode,
        ],
    };
    let hex: String = encode(&list)
        .expect("encode")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        hex,
        "4f4d444c06000800000008000000040000000601000000030f0000803f00000000000000000000803f0000004000004040100000000000000000000080400000804007"
    );
}
