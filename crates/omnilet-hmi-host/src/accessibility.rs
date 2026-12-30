//! Logical accessibility snapshot over DisplayList v2 node ops.

use omnilet_displaylist::{DisplayList, DisplayListError, NodeRole, Op, Rect};

#[derive(Debug, Clone, PartialEq)]
pub struct AccessibilityNode {
    pub id: u32,
    pub role: NodeRole,
    pub rect: Rect,
    pub text: Option<String>,
    pub parent: Option<u32>,
}

struct OpenFrame {
    node_index: usize,
    id: u32,
    bounds: Option<Rect>,
}

fn union_rect(current: Option<Rect>, next: Rect) -> Rect {
    let Some(existing) = current else {
        return next;
    };
    let min_x = existing.x.min(next.x);
    let min_y = existing.y.min(next.y);
    let max_x = (existing.x + existing.width).max(next.x + next.width);
    let max_y = (existing.y + existing.height).max(next.y + next.height);
    Rect { x: min_x, y: min_y, width: max_x - min_x, height: max_y - min_y }
}

pub fn snapshot(list: &DisplayList) -> Result<Vec<AccessibilityNode>, DisplayListError> {
    let mut nodes = Vec::new();
    let mut open: Vec<OpenFrame> = Vec::new();
    for op in &list.ops {
        match op {
            Op::PushNode { id, role } => {
                let parent = open.last().map(|frame| frame.id);
                let node_index = nodes.len();
                nodes.push(AccessibilityNode {
                    id: *id,
                    role: *role,
                    rect: Rect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 },
                    text: None,
                    parent,
                });
                open.push(OpenFrame { node_index, id: *id, bounds: None });
            }
            Op::PopNode => {
                let Some(frame) = open.pop() else {
                    return Err(DisplayListError::UnbalancedNode);
                };
                if let Some(bounds) = frame.bounds {
                    nodes[frame.node_index].rect = bounds;
                }
            }
            Op::FillRect { rect, .. }
            | Op::StrokeRect { rect, .. }
            | Op::FillRoundRect { rect, .. }
            | Op::StrokeRoundRect { rect, .. } => {
                for frame in &mut open {
                    frame.bounds = Some(union_rect(frame.bounds, *rect));
                }
            }
            Op::DrawText { rect, text, .. }
            | Op::DrawTextV3 { rect, text, .. }
            | Op::DrawTextV4 { rect, text, .. } => {
                for frame in &mut open {
                    frame.bounds = Some(union_rect(frame.bounds, *rect));
                }
                if let Some(top) = open.last() {
                    let node = &mut nodes[top.node_index];
                    match &mut node.text {
                        Some(existing) => existing.push_str(text),
                        None => node.text = Some(text.clone()),
                    }
                }
            }
            Op::Clear { .. } | Op::PushClip { .. } | Op::PopClip => {}
            Op::CanvasPushState
            | Op::CanvasPopState
            | Op::CanvasSetTransform { .. }
            | Op::CanvasClearRect { .. }
            | Op::CanvasClipPath { .. }
            | Op::CanvasFillPath { .. }
            | Op::CanvasStrokePath { .. }
            | Op::CanvasFillText { .. }
            | Op::CanvasStrokeText { .. } => {}
        }
    }
    if open.is_empty() {
        Ok(nodes)
    } else {
        Err(DisplayListError::UnbalancedNode)
    }
}
