//! Minimal flex layout tree (taffy) converted to DisplayList v1 commands and
//! pointer hit regions.

use omnilet_displaylist::{Color, DisplayList, MAX_DIMENSION, MAX_OPS, Op, Rect};
use taffy::prelude::{
    AvailableSpace, Dimension, FlexDirection, LengthPercentage, NodeId, Style, TaffyAuto, TaffyTree,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Row,
    Column,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutNode {
    pub id: Option<u32>,
    pub direction: Direction,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub padding: f32,
    pub gap: f32,
    pub fill: Option<Color>,
    pub stroke: Option<(Color, f32)>,
    pub children: Vec<LayoutNode>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitRegion {
    pub id: u32,
    pub rect: Rect,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutOutput {
    pub display_list: DisplayList,
    pub hits: Vec<HitRegion>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutError {
    InvalidViewport,
    InvalidNode,
    LayoutOverflow,
}

fn valid_dimension(value: Option<f32>) -> bool {
    match value {
        Some(v) => v.is_finite() && v >= 0.0,
        None => true,
    }
}

fn validate_node(node: &LayoutNode) -> Result<(), LayoutError> {
    if !valid_dimension(node.width) || !valid_dimension(node.height) {
        return Err(LayoutError::InvalidNode);
    }
    if !node.padding.is_finite() || node.padding < 0.0 {
        return Err(LayoutError::InvalidNode);
    }
    if !node.gap.is_finite() || node.gap < 0.0 {
        return Err(LayoutError::InvalidNode);
    }
    if node.children.is_empty() && (node.width.is_none() || node.height.is_none()) {
        return Err(LayoutError::InvalidNode);
    }
    if let Some((_, width)) = node.stroke {
        if !width.is_finite() || width <= 0.0 {
            return Err(LayoutError::InvalidNode);
        }
        if let (Some(w), Some(h)) = (node.width, node.height) {
            if width > w.min(h) {
                return Err(LayoutError::InvalidNode);
            }
        }
    }
    for child in &node.children {
        validate_node(child)?;
    }
    Ok(())
}

struct Built<'a> {
    node: &'a LayoutNode,
    id: NodeId,
    children: Vec<Built<'a>>,
}

fn dimension(value: Option<f32>) -> Dimension {
    match value {
        Some(v) => Dimension::length(v),
        None => Dimension::AUTO,
    }
}

fn build<'a>(tree: &mut TaffyTree<()>, node: &'a LayoutNode) -> Result<Built<'a>, LayoutError> {
    let mut children = Vec::with_capacity(node.children.len());
    let mut child_ids = Vec::with_capacity(node.children.len());
    for child in &node.children {
        let built = build(tree, child)?;
        child_ids.push(built.id);
        children.push(built);
    }
    let pad = LengthPercentage::length(node.padding);
    let main_gap = LengthPercentage::length(node.gap);
    let zero = LengthPercentage::length(0.0);
    let (gap_width, gap_height) = match node.direction {
        Direction::Row => (main_gap, zero),
        Direction::Column => (zero, main_gap),
    };
    let style = Style {
        flex_direction: match node.direction {
            Direction::Row => FlexDirection::Row,
            Direction::Column => FlexDirection::Column,
        },
        size: taffy::geometry::Size {
            width: dimension(node.width),
            height: dimension(node.height),
        },
        padding: taffy::geometry::Rect { left: pad, right: pad, top: pad, bottom: pad },
        gap: taffy::geometry::Size { width: gap_width, height: gap_height },
        ..Style::DEFAULT
    };
    let id = if child_ids.is_empty() {
        tree.new_leaf(style).map_err(|_| LayoutError::LayoutOverflow)?
    } else {
        tree.new_with_children(style, &child_ids)
            .map_err(|_| LayoutError::LayoutOverflow)?
    };
    Ok(Built { node, id, children })
}

fn push_op(ops: &mut Vec<Op>, op: Op) -> Result<(), LayoutError> {
    if ops.len() as u64 >= MAX_OPS as u64 {
        return Err(LayoutError::LayoutOverflow);
    }
    ops.push(op);
    Ok(())
}

fn emit(
    tree: &TaffyTree<()>,
    built: &Built<'_>,
    parent_x: f32,
    parent_y: f32,
    ops: &mut Vec<Op>,
    hits: &mut Vec<HitRegion>,
) -> Result<(), LayoutError> {
    let layout = tree.layout(built.id).map_err(|_| LayoutError::LayoutOverflow)?;
    let x = parent_x + layout.location.x;
    let y = parent_y + layout.location.y;
    let width = layout.size.width;
    let height = layout.size.height;
    if ![x, y, width, height].into_iter().all(f32::is_finite) || width < 0.0 || height < 0.0 {
        return Err(LayoutError::LayoutOverflow);
    }
    let rect = Rect { x, y, width, height };
    if let Some(color) = built.node.fill {
        push_op(ops, Op::FillRect { rect, color })?;
    }
    if let Some((color, stroke_width)) = built.node.stroke {
        if !stroke_width.is_finite() || stroke_width <= 0.0 || stroke_width > width.min(height) {
            return Err(LayoutError::LayoutOverflow);
        }
        push_op(ops, Op::StrokeRect { rect, color, width: stroke_width })?;
    }
    if let Some(id) = built.node.id {
        hits.push(HitRegion { id, rect });
    }
    for child in &built.children {
        emit(tree, child, x, y, ops, hits)?;
    }
    Ok(())
}

/// Validate `root`, lay it out at `viewport` with taffy, and return the
/// pre-order DisplayList and hit regions. All coordinates are absolute.
pub fn layout_tree(root: &LayoutNode, viewport: Size, clear: Color) -> Result<LayoutOutput, LayoutError> {
    if viewport.width == 0
        || viewport.height == 0
        || viewport.width > MAX_DIMENSION
        || viewport.height > MAX_DIMENSION
    {
        return Err(LayoutError::InvalidViewport);
    }
    validate_node(root)?;
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let built = build(&mut tree, root)?;
    tree.compute_layout(
        built.id,
        taffy::geometry::Size {
            width: AvailableSpace::Definite(viewport.width as f32),
            height: AvailableSpace::Definite(viewport.height as f32),
        },
    )
    .map_err(|_| LayoutError::LayoutOverflow)?;
    let mut ops = Vec::new();
    push_op(&mut ops, Op::Clear { color: clear })?;
    let mut hits = Vec::new();
    emit(&tree, &built, 0.0, 0.0, &mut ops, &mut hits)?;
    Ok(LayoutOutput {
        display_list: DisplayList { width: viewport.width, height: viewport.height, ops },
        hits,
    })
}
