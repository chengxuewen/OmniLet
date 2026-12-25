//! Track H D5: dynamic HMI session orchestrating events, patches, layout, and rendering.

use std::collections::HashMap;

use omnilet_channel::{Channel, Downstream, EventKind, UpEvent, Upstream};
use omnilet_displaylist::DisplayList;
use omnilet_hmi_render::dynamic::{
    DynamicFrame, DynamicNode, ViewportSize, damage_rects, layout_dynamic, merge_damage_rects,
    parse_dynamic_tree,
};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::{
    PixelFrame, rasterize_damage_pixels_with_fonts, rasterize_pixels_with_fonts,
};
use omnilet_patch::Patch;
use omnilet_render::{DamageRect, DamageReport, Renderer};
use serde_json::Value;

use crate::input::InputRouter;
use crate::runtime::{DynamicError, DynamicRuntime, apply_patch_checked};

#[derive(Debug, Clone, PartialEq)]
pub struct FrameOutcome {
    pub target: String,
    pub seq: u64,
    pub patch: Patch,
    pub damage_rects: Vec<DamageRect>,
    pub full_redraw: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TapOutcome {
    pub target: Option<String>,
    pub outcome: Option<FrameOutcome>,
}

impl TapOutcome {
    fn ignored() -> Self {
        Self { target: None, outcome: None }
    }
}

pub struct DynamicSession {
    runtime: DynamicRuntime,
    channel: Channel,
    viewport: ViewportSize,
    tree: DynamicNode,
    frame: DynamicFrame,
    pixel_frame: PixelFrame,
    state: Value,
    state_json: String,
    damage: Vec<DamageRect>,
    fonts: FontRegistry,
    router: InputRouter,
    last_applied_seq: u64,
    patches_applied: u64,
}

impl DynamicSession {
    pub fn load(script: &str, viewport: ViewportSize) -> Result<Self, DynamicError> {
        Self::load_with_fonts(script, viewport, FontRegistry::new())
    }

    pub fn load_with_fonts(
        script: &str,
        viewport: ViewportSize,
        fonts: FontRegistry,
    ) -> Result<Self, DynamicError> {
        let mut runtime = DynamicRuntime::new(script)?;
        runtime.load()?;
        let state_json = runtime.state_json()?;
        let state: Value = serde_json::from_str(&state_json)
            .map_err(|e| DynamicError::InvalidState(e.to_string()))?;
        let tree_json = runtime.render_tree_json(&state_json)?;
        let tree = parse_dynamic_tree(&tree_json).map_err(|e| DynamicError::Tree(e.to_string()))?;
        let frame = layout_dynamic(&tree, viewport).map_err(|e| DynamicError::Layout(e.to_string()))?;
        let rendered = rasterize_pixels_with_fonts(&frame.list, &fonts)
            .map_err(|e| DynamicError::Render(format!("initial raster failed: {e:?}")))?;
        let router = InputRouter::new(frame.hits.clone());
        Ok(Self {
            runtime,
            channel: Channel::new(),
            viewport,
            tree,
            frame,
            pixel_frame: rendered,
            state,
            state_json,
            damage: Vec::new(),
            fonts,
            router,
            last_applied_seq: 0,
            patches_applied: 0,
        })
    }

    pub fn frame(&self) -> &DynamicFrame {
        &self.frame
    }

    pub fn display_list(&self) -> &DisplayList {
        &self.frame.list
    }

    pub fn frame_rgba(&self) -> &[u8] {
        &self.pixel_frame.rgba
    }

    pub fn damage_rects(&self) -> &[DamageRect] {
        &self.damage
    }

    pub fn tree(&self) -> &DynamicNode {
        &self.tree
    }

    pub fn state_json(&self) -> &str {
        &self.state_json
    }

    pub fn last_applied_seq(&self) -> u64 {
        self.last_applied_seq
    }

    pub fn patches_applied(&self) -> u64 {
        self.patches_applied
    }

    pub fn viewport(&self) -> ViewportSize {
        self.viewport
    }

    pub fn replace_fonts(&mut self, fonts: FontRegistry) {
        if let Ok(rendered) = rasterize_pixels_with_fonts(&self.frame.list, &fonts) {
            self.fonts = fonts;
            self.pixel_frame = rendered;
            self.damage.clear();
        }
    }

    pub fn report_damage_to(&self, renderer: &mut dyn Renderer) {
        renderer.report_damage_rects(&self.damage);
        renderer.report_damage(DamageReport { full_redraw: false });
    }

    pub fn submit_event(&mut self, view_seq: u64, target: &str) -> Result<(), DynamicError> {
        if target.is_empty() || target.contains('\0') {
            return Err(DynamicError::InvalidTarget(target.to_string()));
        }
        self.channel.submit(UpEvent {
            view_seq,
            kind: EventKind::Tap,
            target: target.to_string(),
        });
        Ok(())
    }

    pub fn drain_event(&mut self) -> Result<Option<FrameOutcome>, DynamicError> {
        let events = self.channel.drain();
        if events.is_empty() {
            return Ok(None);
        }
        let mut chosen: Option<UpEvent> = None;
        let mut remaining: Vec<UpEvent> = Vec::new();
        for event in events {
            if chosen.is_none() && event.view_seq <= self.last_applied_seq {
                chosen = Some(event);
            } else {
                remaining.push(event);
            }
        }
        for event in remaining {
            self.channel.submit(event);
        }
        let Some(event) = chosen else {
            return Ok(None);
        };
        debug_assert_eq!(event.kind, EventKind::Tap);
        let outcome = self.dispatch_target(&event.target)?;
        Ok(Some(outcome))
    }

    pub fn apply_event(&mut self, target: &str) -> Result<FrameOutcome, DynamicError> {
        self.submit_event(self.last_applied_seq, target)?;
        match self.drain_event()? {
            Some(outcome) => Ok(outcome),
            None => Err(DynamicError::State("event was not dispatched".into())),
        }
    }

    pub fn tap_at(&mut self, x: f32, y: f32) -> Result<TapOutcome, DynamicError> {
        let _ = self.router.down(x, y);
        let Some(id) = self.router.up(x, y) else {
            return Ok(TapOutcome::ignored());
        };
        self.tap_hit_id(id)
    }

    pub fn tap_hit_id(&mut self, id: u32) -> Result<TapOutcome, DynamicError> {
        if id == 0 || id as usize > self.frame.nodes.len() {
            return Err(DynamicError::InvalidTarget(format!("hit id {id}")));
        }
        let target = self.frame.nodes[id as usize - 1].uid.clone();
        if find_node(&self.tree, &target).and_then(|node| node.tap.as_ref()).is_none() {
            return Ok(TapOutcome::ignored());
        }
        self.submit_event(self.last_applied_seq, &target)?;
        let outcome = match self.drain_event()? {
            Some(outcome) => Some(outcome),
            None => return Ok(TapOutcome { target: Some(target), outcome: None }),
        };
        Ok(TapOutcome { target: Some(target), outcome })
    }

    fn dispatch_target(&mut self, target: &str) -> Result<FrameOutcome, DynamicError> {
        let method = match find_node(&self.tree, target).and_then(|node| node.tap.clone()) {
            Some(method) => method,
            None => return Err(DynamicError::InvalidTarget(target.to_string())),
        };
        self.runtime.set_applied_seq(self.last_applied_seq);
        if let Err(error) = self.runtime.invoke(target, &method, self.last_applied_seq) {
            let _ = self.runtime.restore_state_json(&self.state_json);
            return Err(error);
        }
        match self.finish_dispatch(target) {
            Ok(outcome) => Ok(outcome),
            Err(error) => match self.runtime.restore_state_json(&self.state_json) {
                Ok(()) => Err(error),
                Err(restore) => Err(DynamicError::State(format!(
                    "{error}; restore failed: {restore}"
                ))),
            },
        }
    }

    fn finish_dispatch(&mut self, target: &str) -> Result<FrameOutcome, DynamicError> {
        let Some(patch) = self.runtime.take_patch()? else {
            return Ok(FrameOutcome {
                target: target.to_string(),
                seq: self.last_applied_seq,
                patch: Patch::new(Vec::new()),
                damage_rects: Vec::new(),
                full_redraw: false,
            });
        };
        let candidate_state = apply_patch_checked(&self.state, &patch)?;
        let candidate_state_json = serde_json::to_string(&candidate_state)
            .map_err(|e| DynamicError::InvalidState(e.to_string()))?;
        let tree_json = self.runtime.render_tree_json(&candidate_state_json)?;
        let candidate_tree = parse_dynamic_tree(&tree_json)
            .map_err(|e| DynamicError::Tree(e.to_string()))?;
        let candidate_frame = layout_dynamic(&candidate_tree, self.viewport)
            .map_err(|e| DynamicError::Layout(e.to_string()))?;
        let mut raw_damage = damage_rects(
            &self.frame.nodes,
            &candidate_frame.nodes,
            self.viewport.width,
            self.viewport.height,
        );
        raw_damage.extend(content_damage(
            &self.tree,
            &candidate_tree,
            &self.frame,
            &candidate_frame,
        ));
        let candidate_damage = merge_damage_rects(
            &raw_damage,
            self.viewport.width,
            self.viewport.height,
        );
        let candidate_pixels = match rasterize_damage_pixels_with_fonts(
            &candidate_frame.list,
            &self.fonts,
            &self.pixel_frame,
            &candidate_damage,
        ) {
            Ok(pixels) => pixels,
            Err(_) => rasterize_pixels_with_fonts(&candidate_frame.list, &self.fonts)
                .map_err(|e| DynamicError::Render(format!("candidate raster failed: {e:?}")))?,
        };
        self.channel.push(patch.clone());
        let mut frames = self.channel.flush();
        if frames.len() != 1 {
            return Err(DynamicError::State(format!(
                "channel flush returned {} frames",
                frames.len()
            )));
        }
        let down = frames.remove(0);
        let new_seq = down.seq;
        self.runtime.set_applied_seq(new_seq);
        self.state = candidate_state;
        self.state_json = candidate_state_json;
        self.tree = candidate_tree;
        self.frame = candidate_frame;
        self.pixel_frame = candidate_pixels;
        self.router.replace_hits(self.frame.hits.clone());
        self.last_applied_seq = new_seq;
        self.damage = candidate_damage.clone();
        self.patches_applied += 1;
        Ok(FrameOutcome {
            target: target.to_string(),
            seq: new_seq,
            patch: down.patch,
            damage_rects: candidate_damage,
            full_redraw: false,
        })
    }
}

fn find_node<'a>(node: &'a DynamicNode, uid: &str) -> Option<&'a DynamicNode> {
    if node.uid == uid {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_node(child, uid))
}

fn collect_nodes<'a>(node: &'a DynamicNode, out: &mut HashMap<&'a str, &'a DynamicNode>) {
    out.insert(node.uid.as_str(), node);
    for child in &node.children {
        collect_nodes(child, out);
    }
}

fn collect_rects<'a>(frame: &'a DynamicFrame, out: &mut HashMap<&'a str, DamageRect>) {
    for node in &frame.nodes {
        out.insert(node.uid.as_str(), node.rect);
    }
}

fn node_self_changed(a: &DynamicNode, b: &DynamicNode) -> bool {
    a.role != b.role || a.style != b.style || a.text != b.text || a.tap != b.tap
}

fn content_damage(
    prev_tree: &DynamicNode,
    next_tree: &DynamicNode,
    prev_frame: &DynamicFrame,
    next_frame: &DynamicFrame,
) -> Vec<DamageRect> {
    let mut prev_nodes = HashMap::new();
    let mut next_nodes = HashMap::new();
    collect_nodes(prev_tree, &mut prev_nodes);
    collect_nodes(next_tree, &mut next_nodes);
    let mut prev_rects = HashMap::new();
    let mut next_rects = HashMap::new();
    collect_rects(prev_frame, &mut prev_rects);
    collect_rects(next_frame, &mut next_rects);
    let mut extra = Vec::new();
    for (uid, prev_node) in prev_nodes {
        if let Some(next_node) = next_nodes.get(uid) {
            if node_self_changed(prev_node, next_node) {
                if let Some(rect) = prev_rects.get(uid) {
                    extra.push(*rect);
                }
                if let Some(rect) = next_rects.get(uid) {
                    extra.push(*rect);
                }
            }
        }
    }
    extra
}
