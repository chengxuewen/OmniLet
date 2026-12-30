//! Dynamic-tree canvas command parsing and DisplayList v6 origin offsetting.
use omnilet_displaylist::{CanvasPaint, Color, FillRule, GradientStop, LineCap, LineJoin, Op, PathVerb, Rect, TextAlign, TextBaseline};
use serde_json::Value;

use crate::dynamic::DynamicLayoutError;

fn num(obj: &serde_json::Map<String, Value>, key: &str) -> Result<f32, DynamicLayoutError> {
    obj.get(key)
        .and_then(Value::as_f64)
        .map(|v| v as f32)
        .filter(|v| v.is_finite())
        .ok_or_else(|| DynamicLayoutError::InvalidTree(format!("canvas field {key} must be finite number")))
}

fn color(v: &Value) -> Result<Color, DynamicLayoutError> {
    let o = v.as_object().ok_or_else(|| DynamicLayoutError::InvalidTree("canvas color must be object".into()))?;
    let byte = |k: &str| -> Result<u8, DynamicLayoutError> {
        o.get(k).and_then(Value::as_u64).and_then(|n| u8::try_from(n).ok())
            .ok_or_else(|| DynamicLayoutError::InvalidTree(format!("canvas color {k} invalid")))
    };
    Ok(Color { r: byte("r")?, g: byte("g")?, b: byte("b")?, a: byte("a")? })
}

fn paint(v: &Value) -> Result<CanvasPaint, DynamicLayoutError> {
    let o = v.as_object().ok_or_else(|| DynamicLayoutError::InvalidTree("canvas paint must be object".into()))?;
    let kind = o.get("kind").and_then(Value::as_str).ok_or_else(|| DynamicLayoutError::InvalidTree("canvas paint kind missing".into()))?;
    match kind {
        "solid" => {
            let c = o.get("color").ok_or_else(|| DynamicLayoutError::InvalidTree("canvas solid color missing".into()))?;
            Ok(CanvasPaint::Solid(color(c)?))
        }
        "linear" | "radial" => {
            let stops_v = o.get("stops").and_then(Value::as_array).ok_or_else(|| DynamicLayoutError::InvalidTree("canvas stops missing".into()))?;
            let mut stops = Vec::with_capacity(stops_v.len());
            for s in stops_v {
                let so = s.as_object().ok_or_else(|| DynamicLayoutError::InvalidTree("canvas stop invalid".into()))?;
                stops.push(GradientStop { offset: num(so, "offset")?, color: color(so.get("color").ok_or_else(|| DynamicLayoutError::InvalidTree("stop color missing".into()))?)? });
            }
            if kind == "linear" {
                Ok(CanvasPaint::Linear { x0: num(o, "x0")?, y0: num(o, "y0")?, x1: num(o, "x1")?, y1: num(o, "y1")?, stops })
            } else {
                Ok(CanvasPaint::Radial { x0: num(o, "x0")?, y0: num(o, "y0")?, r0: num(o, "r0")?, x1: num(o, "x1")?, y1: num(o, "y1")?, r1: num(o, "r1")?, stops })
            }
        }
        other => Err(DynamicLayoutError::InvalidTree(format!("unknown canvas paint kind {other}"))),
    }
}

fn path(v: &Value) -> Result<Vec<PathVerb>, DynamicLayoutError> {
    let arr = v.as_array().ok_or_else(|| DynamicLayoutError::InvalidTree("canvas path must be array".into()))?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let o = item.as_object().ok_or_else(|| DynamicLayoutError::InvalidTree("canvas path verb invalid".into()))?;
        let k = o.get("k").and_then(Value::as_str).ok_or_else(|| DynamicLayoutError::InvalidTree("canvas path verb kind missing".into()))?;
        out.push(match k {
            "move" => PathVerb::MoveTo { x: num(o, "x")?, y: num(o, "y")? },
            "line" => PathVerb::LineTo { x: num(o, "x")?, y: num(o, "y")? },
            "quad" => PathVerb::QuadTo { cx: num(o, "cx")?, cy: num(o, "cy")?, x: num(o, "x")?, y: num(o, "y")? },
            "cubic" => PathVerb::CubicTo { c1x: num(o, "c1x")?, c1y: num(o, "c1y")?, c2x: num(o, "c2x")?, c2y: num(o, "c2y")?, x: num(o, "x")?, y: num(o, "y")? },
            "close" => PathVerb::Close,
            other => return Err(DynamicLayoutError::InvalidTree(format!("unknown canvas path verb {other}"))),
        });
    }
    Ok(out)
}

fn rect(v: &Value) -> Result<Rect, DynamicLayoutError> {
    let o = v.as_object().ok_or_else(|| DynamicLayoutError::InvalidTree("canvas rect must be object".into()))?;
    Ok(Rect { x: num(o, "x")?, y: num(o, "y")?, width: num(o, "width")?, height: num(o, "height")? })
}

pub fn parse_canvas(value: &Value) -> Result<Vec<Op>, DynamicLayoutError> {
    let arr = value.as_array().or_else(|| value.get("commands").and_then(Value::as_array)).ok_or_else(|| DynamicLayoutError::InvalidTree("canvas must be array or {commands}".into()))?;
    let mut ops = Vec::with_capacity(arr.len());
    for item in arr {
        let o = item.as_object().ok_or_else(|| DynamicLayoutError::InvalidTree("canvas op must be object".into()))?;
        let kind = o.get("op").and_then(Value::as_str).ok_or_else(|| DynamicLayoutError::InvalidTree("canvas op missing".into()))?;
        let op = match kind {
            "pushState" => Op::CanvasPushState,
            "popState" => Op::CanvasPopState,
            "setTransform" => Op::CanvasSetTransform { a: num(o,"a")?, b: num(o,"b")?, c: num(o,"c")?, d: num(o,"d")?, e: num(o,"e")?, f: num(o,"f")? },
            "clearRect" => Op::CanvasClearRect { rect: rect(o.get("rect").ok_or_else(|| DynamicLayoutError::InvalidTree("clearRect rect missing".into()))?)? },
            "clipPath" => Op::CanvasClipPath {
                rule: if o.get("rule").and_then(Value::as_u64) == Some(1) { FillRule::EvenOdd } else { FillRule::NonZero },
                path: path(o.get("path").ok_or_else(|| DynamicLayoutError::InvalidTree("clip path missing".into()))?)?,
            },
            "fillPath" => Op::CanvasFillPath {
                rule: if o.get("rule").and_then(Value::as_u64) == Some(1) { FillRule::EvenOdd } else { FillRule::NonZero },
                paint: paint(o.get("paint").ok_or_else(|| DynamicLayoutError::InvalidTree("fill paint missing".into()))?)?,
                path: path(o.get("path").ok_or_else(|| DynamicLayoutError::InvalidTree("fill path missing".into()))?)?,
            },
            "strokePath" => {
                let cap = match o.get("cap").and_then(Value::as_u64) { Some(1) => LineCap::Round, Some(2) => LineCap::Square, _ => LineCap::Butt };
                let join = match o.get("join").and_then(Value::as_u64) { Some(1) => LineJoin::Round, Some(2) => LineJoin::Bevel, _ => LineJoin::Miter };
                let dash = o.get("dash").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_f64).map(|v| v as f32).collect()).unwrap_or_default();
                Op::CanvasStrokePath {
                    paint: paint(o.get("paint").ok_or_else(|| DynamicLayoutError::InvalidTree("stroke paint missing".into()))?)?,
                    width: num(o,"width")?,
                    cap,
                    join,
                    miter_limit: o.get("miterLimit").and_then(Value::as_f64).unwrap_or(10.0) as f32,
                    dash,
                    dash_offset: o.get("dashOffset").and_then(Value::as_f64).unwrap_or(0.0) as f32,
                    path: path(o.get("path").ok_or_else(|| DynamicLayoutError::InvalidTree("stroke path missing".into()))?)?,
                }
            }
            "fillText" | "strokeText" => {
                let align = match o.get("align").and_then(Value::as_u64) { Some(1) => TextAlign::Right, Some(2) => TextAlign::Center, Some(3) => TextAlign::Start, Some(4) => TextAlign::End, _ => TextAlign::Left };
                let baseline = match o.get("baseline").and_then(Value::as_u64) { Some(1) => TextBaseline::Top, Some(2) => TextBaseline::Middle, Some(3) => TextBaseline::Bottom, Some(4) => TextBaseline::Ideographic, Some(5) => TextBaseline::Hanging, _ => TextBaseline::Alphabetic };
                let text = o.get("text").and_then(Value::as_str).unwrap_or("").to_owned();
                let font = o.get("font").and_then(Value::as_str).unwrap_or("default").to_owned();
                let font_size = num(o, "fontSize")?;
                let letter_spacing = o.get("letterSpacing").and_then(Value::as_f64).unwrap_or(0.0) as f32;
                let p = paint(o.get("paint").ok_or_else(|| DynamicLayoutError::InvalidTree("text paint missing".into()))?)?;
                let x = num(o,"x")?; let y = num(o,"y")?;
                if kind == "fillText" {
                    Op::CanvasFillText { x, y, paint: p, font_size, font, align, baseline, letter_spacing, text }
                } else {
                    Op::CanvasStrokeText { x, y, paint: p, font_size, font, align, baseline, letter_spacing, stroke_width: o.get("strokeWidth").and_then(Value::as_f64).unwrap_or(1.0) as f32, text }
                }
            }
            other => return Err(DynamicLayoutError::InvalidTree(format!("unknown canvas op {other}"))),
        };
        ops.push(op);
    }
    Ok(ops)
}

fn offset_path(verbs: &[PathVerb], ox: f32, oy: f32) -> Vec<PathVerb> {
    verbs.iter().map(|v| match *v {
        PathVerb::MoveTo { x, y } => PathVerb::MoveTo { x: x + ox, y: y + oy },
        PathVerb::LineTo { x, y } => PathVerb::LineTo { x: x + ox, y: y + oy },
        PathVerb::QuadTo { cx, cy, x, y } => PathVerb::QuadTo { cx: cx + ox, cy: cy + oy, x: x + ox, y: y + oy },
        PathVerb::CubicTo { c1x, c1y, c2x, c2y, x, y } => PathVerb::CubicTo { c1x: c1x + ox, c1y: c1y + oy, c2x: c2x + ox, c2y: c2y + oy, x: x + ox, y: y + oy },
        PathVerb::Close => PathVerb::Close,
    }).collect()
}

fn offset_paint(p: &CanvasPaint, ox: f32, oy: f32) -> CanvasPaint {
    match p {
        CanvasPaint::Solid(c) => CanvasPaint::Solid(*c),
        CanvasPaint::Linear { x0, y0, x1, y1, stops } => CanvasPaint::Linear { x0: x0 + ox, y0: y0 + oy, x1: x1 + ox, y1: y1 + oy, stops: stops.clone() },
        CanvasPaint::Radial { x0, y0, r0, x1, y1, r1, stops } => CanvasPaint::Radial { x0: x0 + ox, y0: y0 + oy, r0: *r0, x1: x1 + ox, y1: y1 + oy, r1: *r1, stops: stops.clone() },
    }
}

pub fn emit_canvas(ops: &[Op], ox: f32, oy: f32, clip: Rect, out: &mut Vec<Op>) -> Result<(), DynamicLayoutError> {
    out.push(Op::PushClip { rect: clip });
    for op in ops {
        let shifted = match op {
            Op::CanvasSetTransform { a, b, c, d, e, f } => Op::CanvasSetTransform {
                a: *a,
                b: *b,
                c: *c,
                d: *d,
                // Canvas coordinates are stored offset by the canvas origin, so conjugate
                // the local transform matrix with that translation (identity stays e,f).
                e: *e + ox - a * ox - c * oy,
                f: *f + oy - b * ox - d * oy,
            },
            Op::CanvasClearRect { rect } => Op::CanvasClearRect { rect: Rect { x: rect.x + ox, y: rect.y + oy, ..*rect } },
            Op::CanvasClipPath { rule, path } => Op::CanvasClipPath { rule: *rule, path: offset_path(path, ox, oy) },
            Op::CanvasFillPath { rule, paint, path } => Op::CanvasFillPath { rule: *rule, paint: offset_paint(paint, ox, oy), path: offset_path(path, ox, oy) },
            Op::CanvasStrokePath { paint, width, cap, join, miter_limit, dash, dash_offset, path } => Op::CanvasStrokePath { paint: offset_paint(paint, ox, oy), width: *width, cap: *cap, join: *join, miter_limit: *miter_limit, dash: dash.clone(), dash_offset: *dash_offset, path: offset_path(path, ox, oy) },
            Op::CanvasFillText { x, y, paint, font_size, font, align, baseline, letter_spacing, text } => Op::CanvasFillText { x: x + ox, y: y + oy, paint: offset_paint(paint, ox, oy), font_size: *font_size, font: font.clone(), align: *align, baseline: *baseline, letter_spacing: *letter_spacing, text: text.clone() },
            Op::CanvasStrokeText { x, y, paint, font_size, font, align, baseline, letter_spacing, stroke_width, text } => Op::CanvasStrokeText { x: x + ox, y: y + oy, paint: offset_paint(paint, ox, oy), font_size: *font_size, font: font.clone(), align: *align, baseline: *baseline, letter_spacing: *letter_spacing, stroke_width: *stroke_width, text: text.clone() },
            other => other.clone(),
        };
        out.push(shifted);
    }
    out.push(Op::PopClip);
    Ok(())
}
