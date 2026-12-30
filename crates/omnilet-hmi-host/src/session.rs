//! Track H D5: dynamic HMI session orchestrating events, patches, layout, and rendering.

use std::collections::HashMap;
use std::sync::Arc;

use omnilet_channel::{Channel, Downstream, EventKind, UpEvent, Upstream};
use omnilet_jsengine::ScriptEngineFactory;
use omnilet_displaylist::DisplayList;
use omnilet_hmi_render::dynamic::{
    DynamicFrame, DynamicNode, InputCaretPixels, InputRenderState, ViewportSize, damage_rects,
    input_caret_pixels, input_caret_rect, input_damage_rects, layout_dynamic,
    layout_dynamic_with_input, merge_damage_rects, parse_dynamic_tree,
};
use omnilet_hmi_render::font::{FontRegistry, measure_canvas_text};
use omnilet_hmi_render::renderer::{
    PixelFrame, rasterize_damage_pixels_with_fonts, rasterize_pixels_with_fonts,
    rasterize_pixels_with_fonts_scaled,
};
use omnilet_patch::Patch;
use omnilet_render::{DamageRect, DamageReport, Renderer};
use serde_json::Value;

use crate::editor::{EditKey, EditorCall, InputEditor};
use crate::input::InputRouter;
use crate::runtime::{DynamicError, DynamicRuntime, apply_patch_checked, platform_engine_factory};
mod edit;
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
        Self {
            target: None,
            outcome: None,
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationFrame {
    pub damage_rects: Vec<DamageRect>,
    pub full_redraw: bool,
    pub work_ms: f32,
    pub raster_ms: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InputOutcome {
    pub target: Option<String>,
    pub focused: Option<String>,
    pub value: Option<String>,
    pub outcome: Option<FrameOutcome>,
    pub damage_rects: Vec<DamageRect>,
}
enum PendingCall {
    Editor(EditorCall),
    Tap { target: String, method: String },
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
    fonts: Arc<FontRegistry>,
    scale: f32,
    router: InputRouter,
    editor: InputEditor,
    last_applied_seq: u64,
    patches_applied: u64,
    hovered_canvas: Option<String>,
    pressed_canvas: Option<(String, f32, f32)>,
}

fn validate_session_scale(scale: f32) -> Result<(), DynamicError> {
    if !scale.is_finite() || scale <= 0.0 {
        return Err(DynamicError::Render("invalid scale factor".into()));
    }
    Ok(())
}

fn scale_damage_rects(scale: f32, rects: &[DamageRect]) -> Vec<DamageRect> {
    if scale == 1.0 {
        return rects.to_vec();
    }
    rects
        .iter()
        .map(|rect| {
            let x0 = (rect.x as f64 * scale as f64).round() as i32;
            let y0 = (rect.y as f64 * scale as f64).round() as i32;
            let x1 = ((rect.x + rect.width as i32) as f64 * scale as f64).round() as i32;
            let y1 = ((rect.y + rect.height as i32) as f64 * scale as f64).round() as i32;
            DamageRect {
                x: x0,
                y: y0,
                width: (x1 - x0).max(0) as u32,
                height: (y1 - y0).max(0) as u32,
            }
        })
        .collect()
}

impl DynamicSession {
    pub fn load(script: &str, viewport: ViewportSize) -> Result<Self, DynamicError> {
        Self::load_with_fonts(script, viewport, FontRegistry::new())
    }

    pub fn load_with_scale(
        script: &str,
        viewport: ViewportSize,
        scale: f32,
    ) -> Result<Self, DynamicError> {
        Self::load_with_fonts_scale(script, viewport, FontRegistry::new(), scale)
    }

    pub fn load_with_fonts(
        script: &str,
        viewport: ViewportSize,
        fonts: FontRegistry,
    ) -> Result<Self, DynamicError> {
        Self::load_with_fonts_scale(script, viewport, fonts, 1.0)
    }

    pub fn load_with_fonts_scale(
        script: &str,
        viewport: ViewportSize,
        fonts: FontRegistry,
        scale: f32,
    ) -> Result<Self, DynamicError> {
        Self::load_with_fonts_scale_factory(
            script,
            viewport,
            fonts,
            scale,
            platform_engine_factory(),
        )
    }

    pub fn load_with_factory(
        script: &str,
        viewport: ViewportSize,
        factory: Arc<dyn ScriptEngineFactory>,
    ) -> Result<Self, DynamicError> {
        Self::load_with_fonts_scale_factory(
            script,
            viewport,
            FontRegistry::new(),
            1.0,
            factory,
        )
    }

    fn load_with_fonts_scale_factory(
        script: &str,
        viewport: ViewportSize,
        fonts: FontRegistry,
        scale: f32,
        factory: Arc<dyn ScriptEngineFactory>,
    ) -> Result<Self, DynamicError> {
        validate_session_scale(scale)?;
        let fonts = Arc::new(fonts);
        let mut runtime = DynamicRuntime::with_factory(script, factory)?;
        struct HostMetrics(Arc<FontRegistry>);
        impl omnilet_jsengine::TextMetricsProvider for HostMetrics {
            fn measure_text(&self, font: &str, text: &str, font_size: f32, letter_spacing: f32) -> Result<omnilet_jsengine::TextMetrics, String> {
                measure_canvas_text(&self.0, font, text, font_size, letter_spacing)
                    .map(|m| omnilet_jsengine::TextMetrics { width: m.width, ascent: m.ascent, descent: m.descent })
                    .map_err(|e| format!("{e:?}"))
            }
        }
        runtime.set_text_metrics_provider(Arc::new(HostMetrics(Arc::clone(&fonts))))?;
        runtime.load()?;
        let state_json = runtime.state_json()?;
        let state: Value = serde_json::from_str(&state_json)
            .map_err(|e| DynamicError::InvalidState(e.to_string()))?;
        let tree_json = runtime.render_tree_json_in_viewport(&state_json, viewport)?;
        let tree = parse_dynamic_tree(&tree_json).map_err(|e| DynamicError::Tree(e.to_string()))?;
        let frame =
            layout_dynamic(&tree, viewport).map_err(|e| DynamicError::Layout(e.to_string()))?;
        let rendered = if scale == 1.0 {
            rasterize_pixels_with_fonts(&frame.list, &fonts)
        } else {
            rasterize_pixels_with_fonts_scaled(&frame.list, &fonts, scale)
        }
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
            scale,
            router,
            editor: InputEditor::new(),
            last_applied_seq: 0,
            patches_applied: 0,
            hovered_canvas: None,
            pressed_canvas: None,
        })
    }

    pub fn scale(&self) -> f32 {
        self.scale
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

    pub fn pixel_width(&self) -> u32 {
        self.pixel_frame.width
    }

    pub fn pixel_height(&self) -> u32 {
        self.pixel_frame.height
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

    pub fn editor(&self) -> &InputEditor {
        &self.editor
    }

    pub fn input_caret(&self) -> Result<Option<InputCaretPixels>, DynamicError> {
        let state = Self::render_state(&self.editor);
        let Some(caret) = input_caret_rect(&self.tree, &self.frame, &state, &self.fonts)
            .map_err(|error| DynamicError::Layout(error.to_string()))?
        else {
            return Ok(None);
        };
        let pixels =
            input_caret_pixels(caret).map_err(|error| DynamicError::Layout(error.to_string()))?;
        Ok(Some(pixels))
    }

    pub fn replace_fonts(&mut self, fonts: FontRegistry) {
        let state = Self::render_state(&self.editor);
        let Ok(frame) =
            layout_dynamic_with_input(&self.tree, self.viewport, Some(&state), Some(&fonts))
        else {
            return;
        };
        let rendered = if self.scale == 1.0 {
            rasterize_pixels_with_fonts(&frame.list, &fonts)
        } else {
            rasterize_pixels_with_fonts_scaled(&frame.list, &fonts, self.scale)
        };
        let Ok(rendered) = rendered else {
            return;
        };
        self.fonts = Arc::new(fonts);
        self.frame = frame;
        self.pixel_frame = rendered;
        self.router.replace_hits(self.frame.hits.clone());
        self.damage.clear();
    }

    pub fn resize(&mut self, viewport: ViewportSize) -> Result<(), DynamicError> {
        if viewport.width == 0
            || viewport.height == 0
            || viewport.width > omnilet_displaylist::MAX_DIMENSION
            || viewport.height > omnilet_displaylist::MAX_DIMENSION
        {
            return Err(DynamicError::Layout("invalid viewport".into()));
        }
        let tree_json = self
            .runtime
            .render_tree_json_in_viewport(&self.state_json, viewport)?;
        let tree =
            parse_dynamic_tree(&tree_json).map_err(|error| DynamicError::Tree(error.to_string()))?;
        let state = Self::render_state(&self.editor);
        let frame = layout_dynamic_with_input(&tree, viewport, Some(&state), Some(&self.fonts))
            .map_err(|error| DynamicError::Layout(error.to_string()))?;
        let rendered = if self.scale == 1.0 {
            rasterize_pixels_with_fonts(&frame.list, &self.fonts)
        } else {
            rasterize_pixels_with_fonts_scaled(&frame.list, &self.fonts, self.scale)
        }
        .map_err(|error| DynamicError::Render(format!("resize raster failed: {error:?}")))?;
        self.viewport = viewport;
        self.tree = tree;
        self.frame = frame;
        self.pixel_frame = rendered;
        self.router.replace_hits(self.frame.hits.clone());
        self.damage.clear();
        Ok(())
    }

    pub fn report_damage_to(&self, renderer: &mut dyn Renderer) {
        renderer.report_damage_rects(&self.damage);
        renderer.report_damage(DamageReport { full_redraw: false });
    }

    fn render_state(editor: &InputEditor) -> InputRenderState {
        InputRenderState {
            focused_uid: editor.focused_uid().map(str::to_string),
            cursor: editor.cursor(),
            preedit: editor.preedit().map(|composition| composition.text.clone()),
            selection: editor.selection(),
        }
    }

    fn outcome_from_editor(
        &self,
        target: Option<String>,
        outcome: Option<FrameOutcome>,
        damage_rects: Vec<DamageRect>,
    ) -> InputOutcome {
        let focused = self.editor.focused_uid().map(str::to_string);
        let value = focused.as_ref().map(|_| self.editor.value().to_string());
        InputOutcome {
            target,
            focused,
            value,
            outcome,
            damage_rects,
        }
    }

    fn editor_state_changed(prev: &InputEditor, next: &InputEditor) -> bool {
        Self::render_state(prev) != Self::render_state(next) || prev.value() != next.value()
    }

    fn commit_local_editor(
        &mut self,
        prev_state: &InputRenderState,
        candidate_editor: InputEditor,
    ) -> Result<Vec<DamageRect>, DynamicError> {
        let next_state = Self::render_state(&candidate_editor);
        let candidate_frame = layout_dynamic_with_input(
            &self.tree,
            self.viewport,
            Some(&next_state),
            Some(&self.fonts),
        )
        .map_err(|e| DynamicError::Layout(e.to_string()))?;
        let damage = input_damage_rects(
            Some(prev_state),
            Some(&next_state),
            &self.frame.nodes,
            &candidate_frame.nodes,
            self.viewport.width,
            self.viewport.height,
        );
        let candidate_pixels = if self.scale == 1.0 {
            match rasterize_damage_pixels_with_fonts(
                &candidate_frame.list,
                &self.fonts,
                &self.pixel_frame,
                &damage,
            ) {
                Ok(pixels) => pixels,
                Err(_) => rasterize_pixels_with_fonts(&candidate_frame.list, &self.fonts)
                    .map_err(|e| DynamicError::Render(format!("candidate raster failed: {e:?}")))?,
            }
        } else {
            rasterize_pixels_with_fonts_scaled(&candidate_frame.list, &self.fonts, self.scale)
                .map_err(|e| DynamicError::Render(format!("candidate raster failed: {e:?}")))?
        };
        let physical_damage = scale_damage_rects(self.scale, &damage);
        self.editor = candidate_editor;
        self.frame = candidate_frame;
        self.pixel_frame = candidate_pixels;
        self.router.replace_hits(self.frame.hits.clone());
        self.damage = physical_damage.clone();
        Ok(physical_damage)
    }

    fn finish_local_or_noop(
        &mut self,
        target: Option<String>,
        prev_editor: &InputEditor,
        prev_state: &InputRenderState,
        candidate_editor: InputEditor,
    ) -> Result<InputOutcome, DynamicError> {
        if Self::editor_state_changed(prev_editor, &candidate_editor) {
            let damage = self.commit_local_editor(prev_state, candidate_editor)?;
            Ok(self.outcome_from_editor(target, None, damage))
        } else {
            Ok(self.outcome_from_editor(target, None, Vec::new()))
        }
    }

    fn restore_runtime_error(&mut self, error: DynamicError) -> DynamicError {
        let committed = self.state_json.clone();
        match self.runtime.restore_state_json(&committed) {
            Ok(()) => error,
            Err(restore) => DynamicError::State(format!("{error}; restore failed: {restore}")),
        }
    }

    fn execute_grouped(
        &mut self,
        target: Option<String>,
        prev_state: &InputRenderState,
        candidate_editor: InputEditor,
        calls: Vec<PendingCall>,
    ) -> Result<InputOutcome, DynamicError> {
        let result =
            self.execute_grouped_internal(target.clone(), prev_state, candidate_editor, calls);
        match result {
            Ok(outcome) => Ok(outcome),
            Err(error) => Err(self.restore_runtime_error(error)),
        }
    }

    fn execute_grouped_internal(
        &mut self,
        target: Option<String>,
        prev_state: &InputRenderState,
        mut candidate_editor: InputEditor,
        calls: Vec<PendingCall>,
    ) -> Result<InputOutcome, DynamicError> {
        let seq = self.last_applied_seq;
        self.runtime.set_applied_seq(seq);
        let first_uid = calls.first().map(|call| match call {
            PendingCall::Editor(editor) => editor.uid.clone(),
            PendingCall::Tap { target, .. } => target.clone(),
        });
        for call in calls {
            match call {
                PendingCall::Editor(editor) => {
                    let event_json = editor.event.to_json();
                    self.runtime.invoke_with_event(
                        &editor.uid,
                        &editor.method,
                        seq,
                        &event_json,
                    )?;
                }
                PendingCall::Tap { target, method } => {
                    self.runtime.invoke(&target, &method, seq)?;
                }
            }
        }
        let Some(patch) = self.runtime.take_patch()? else {
            candidate_editor.reconcile(&self.tree);
            let damage = if Self::editor_state_changed(&self.editor, &candidate_editor) {
                self.commit_local_editor(prev_state, candidate_editor)?
            } else {
                Vec::new()
            };
            return Ok(self.outcome_from_editor(target, None, damage));
        };
        let candidate_state = apply_patch_checked(&self.state, &patch)?;
        let candidate_state_json = serde_json::to_string(&candidate_state)
            .map_err(|e| DynamicError::InvalidState(e.to_string()))?;
        let tree_json = self
            .runtime
            .render_tree_json_in_viewport(&candidate_state_json, self.viewport)?;
        let candidate_tree =
            parse_dynamic_tree(&tree_json).map_err(|e| DynamicError::Tree(e.to_string()))?;
        candidate_editor.reconcile(&candidate_tree);
        let next_state = Self::render_state(&candidate_editor);
        let candidate_frame = layout_dynamic_with_input(
            &candidate_tree,
            self.viewport,
            Some(&next_state),
            Some(&self.fonts),
        )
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
        raw_damage.extend(input_damage_rects(
            Some(prev_state),
            Some(&next_state),
            &self.frame.nodes,
            &candidate_frame.nodes,
            self.viewport.width,
            self.viewport.height,
        ));
        let candidate_damage =
            merge_damage_rects(&raw_damage, self.viewport.width, self.viewport.height);
        let candidate_pixels = if self.scale == 1.0 {
            match rasterize_damage_pixels_with_fonts(
                &candidate_frame.list,
                &self.fonts,
                &self.pixel_frame,
                &candidate_damage,
            ) {
                Ok(pixels) => pixels,
                Err(_) => rasterize_pixels_with_fonts(&candidate_frame.list, &self.fonts)
                    .map_err(|e| DynamicError::Render(format!("candidate raster failed: {e:?}")))?,
            }
        } else {
            rasterize_pixels_with_fonts_scaled(&candidate_frame.list, &self.fonts, self.scale)
                .map_err(|e| DynamicError::Render(format!("candidate raster failed: {e:?}")))?
        };
        let physical_damage = scale_damage_rects(self.scale, &candidate_damage);
        let frame_target = target
            .clone()
            .or_else(|| candidate_editor.focused_uid().map(str::to_string))
            .or(first_uid)
            .unwrap_or_default();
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
        self.damage = physical_damage.clone();
        self.patches_applied += 1;
        self.editor = candidate_editor;
        let outcome = FrameOutcome {
            target: frame_target,
            seq: new_seq,
            patch: down.patch,
            damage_rects: physical_damage.clone(),
            full_redraw: false,
        };
        Ok(self.outcome_from_editor(target, Some(outcome), physical_damage))
    }

    pub fn pointer_tap(&mut self, x: f32, y: f32) -> Result<InputOutcome, DynamicError> {
        edit::pointer_tap(self, x, y)
    }

    pub fn blur_input(&mut self) -> Result<InputOutcome, DynamicError> {
        let prev_editor = self.editor.clone();
        let prev_state = Self::render_state(&prev_editor);
        let mut candidate_editor = prev_editor.clone();
        let transition = candidate_editor.blur(&self.tree);
        let calls: Vec<PendingCall> = transition
            .calls
            .into_iter()
            .map(PendingCall::Editor)
            .collect();
        if calls.is_empty() {
            self.finish_local_or_noop(None, &prev_editor, &prev_state, candidate_editor)
        } else {
            self.execute_grouped(None, &prev_state, candidate_editor, calls)
        }
    }
    pub fn handle_key(&mut self, key: EditKey) -> Result<InputOutcome, DynamicError> {
        let prev_editor = self.editor.clone();
        let prev_state = Self::render_state(&prev_editor);
        let mut candidate_editor = prev_editor.clone();
        let transition = candidate_editor.handle_key(&self.tree, key)?;
        let target = candidate_editor.focused_uid().map(str::to_string);
        let calls: Vec<PendingCall> = transition
            .calls
            .into_iter()
            .map(PendingCall::Editor)
            .collect();
        if calls.is_empty() {
            self.finish_local_or_noop(target, &prev_editor, &prev_state, candidate_editor)
        } else {
            self.execute_grouped(target, &prev_state, candidate_editor, calls)
        }
    }

    pub fn insert_text(&mut self, text: &str) -> Result<InputOutcome, DynamicError> {
        let prev_editor = self.editor.clone();
        let prev_state = Self::render_state(&prev_editor);
        let mut candidate_editor = prev_editor.clone();
        let transition = candidate_editor.insert_text(&self.tree, text)?;
        let target = candidate_editor.focused_uid().map(str::to_string);
        let calls: Vec<PendingCall> = transition
            .calls
            .into_iter()
            .map(PendingCall::Editor)
            .collect();
        if calls.is_empty() {
            self.finish_local_or_noop(target, &prev_editor, &prev_state, candidate_editor)
        } else {
            self.execute_grouped(target, &prev_state, candidate_editor, calls)
        }
    }

    pub fn ime_preedit(
        &mut self,
        text: &str,
        cursor: Option<usize>,
    ) -> Result<InputOutcome, DynamicError> {
        let prev_editor = self.editor.clone();
        let prev_state = Self::render_state(&prev_editor);
        let mut candidate_editor = prev_editor.clone();
        candidate_editor.ime_preedit(text, cursor)?;
        let target = candidate_editor.focused_uid().map(str::to_string);
        self.finish_local_or_noop(target, &prev_editor, &prev_state, candidate_editor)
    }

    pub fn ime_commit(&mut self, text: &str) -> Result<InputOutcome, DynamicError> {
        let prev_editor = self.editor.clone();
        let prev_state = Self::render_state(&prev_editor);
        let mut candidate_editor = prev_editor.clone();
        let transition = candidate_editor.ime_commit(&self.tree, text)?;
        let target = candidate_editor.focused_uid().map(str::to_string);
        let calls: Vec<PendingCall> = transition
            .calls
            .into_iter()
            .map(PendingCall::Editor)
            .collect();
        if calls.is_empty() {
            self.finish_local_or_noop(target, &prev_editor, &prev_state, candidate_editor)
        } else {
            self.execute_grouped(target, &prev_state, candidate_editor, calls)
        }
    }

    pub fn ime_cancel(&mut self) -> Result<InputOutcome, DynamicError> {
        let prev_editor = self.editor.clone();
        let prev_state = Self::render_state(&prev_editor);
        let mut candidate_editor = prev_editor.clone();
        candidate_editor.ime_cancel();
        let target = candidate_editor.focused_uid().map(str::to_string);
        self.finish_local_or_noop(target, &prev_editor, &prev_state, candidate_editor)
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
        if find_node(&self.tree, &target)
            .and_then(|node| node.tap.as_ref())
            .is_none()
        {
            return Ok(TapOutcome::ignored());
        }
        self.submit_event(self.last_applied_seq, &target)?;
        let outcome = match self.drain_event()? {
            Some(outcome) => Some(outcome),
            None => {
                return Ok(TapOutcome {
                    target: Some(target),
                    outcome: None,
                });
            }
        };
        Ok(TapOutcome {
            target: Some(target),
            outcome,
        })
    }

    pub fn set_perf_metrics(&mut self, json: &str) -> Result<(), DynamicError> {
        self.runtime.set_perf_metrics(json)
    }

    pub fn take_perf_reset(&mut self) -> Result<bool, DynamicError> {
        self.runtime.take_perf_reset()
    }

    pub fn wants_animation_frame(&self) -> Result<bool, DynamicError> {
        self.runtime.has_pending_animation()
    }

    pub fn animation_tick(&mut self, timestamp_ms: u64) -> Result<Option<AnimationFrame>, DynamicError> {
        if !self.runtime.has_pending_animation()? {
            return Ok(None);
        }
        let start = std::time::Instant::now();
        let ran = self.runtime.animation_tick(timestamp_ms)?;
        if !ran {
            return Ok(None);
        }
        let state_json = self.runtime.state_json()?;
        let state: Value = serde_json::from_str(&state_json)
            .map_err(|e| DynamicError::InvalidState(e.to_string()))?;
        let tree_json = self.runtime.render_tree_json_in_viewport(&state_json, self.viewport)?;
        let tree = parse_dynamic_tree(&tree_json).map_err(|e| DynamicError::Tree(e.to_string()))?;
        let frame = layout_dynamic_with_input(&tree, self.viewport, None, Some(&self.fonts))
            .map_err(|e| DynamicError::Layout(e.to_string()))?;
        let work_ms = start.elapsed().as_secs_f32() * 1000.0;
        let raster_start = std::time::Instant::now();
        let mut raw_damage = damage_rects(&self.frame.nodes, &frame.nodes, self.viewport.width, self.viewport.height);
        raw_damage.extend(content_damage(&self.tree, &tree, &self.frame, &frame));
        let damage = merge_damage_rects(&raw_damage, self.viewport.width, self.viewport.height);
        let rendered = if self.scale == 1.0 {
            match rasterize_damage_pixels_with_fonts(&frame.list, &self.fonts, &self.pixel_frame, &damage) {
                Ok(pixels) => pixels,
                Err(_) => rasterize_pixels_with_fonts(&frame.list, &self.fonts)
                    .map_err(|e| DynamicError::Render(format!("animation raster failed: {e:?}")))?,
            }
        } else {
            rasterize_pixels_with_fonts_scaled(&frame.list, &self.fonts, self.scale)
                .map_err(|e| DynamicError::Render(format!("animation raster failed: {e:?}")))?
        };
        let raster_ms = raster_start.elapsed().as_secs_f32() * 1000.0;
        let physical = scale_damage_rects(self.scale, &damage);
        self.state = state;
        self.state_json = state_json;
        self.tree = tree;
        self.frame = frame;
        self.pixel_frame = rendered;
        self.damage = physical.clone();
        self.router.replace_hits(self.frame.hits.clone());
        Ok(Some(AnimationFrame { damage_rects: physical, full_redraw: false, work_ms: work_ms.max(0.0), raster_ms: raster_ms.max(0.0) }))
    }

    fn dispatch_pointer_event(&mut self, target: &str, method: &str, x: f32, y: f32, dx: f32, dy: f32) -> Result<InputOutcome, DynamicError> {
        let payload = serde_json::json!({ "x": x, "y": y, "dx": dx, "dy": dy });
        let event_json = serde_json::to_string(&payload).map_err(|e| DynamicError::Input(e.to_string()))?;
        self.runtime.invoke_with_event(target, method, self.last_applied_seq, &event_json)?;
        let outcome = self.finish_dispatch(target)?;
        let damage = outcome.damage_rects.clone();
        Ok(self.outcome_from_editor(Some(target.to_string()), Some(outcome), damage))
    }

    pub fn pointer_down(&mut self, x: f32, y: f32) -> Result<InputOutcome, DynamicError> {
        let Some(id) = self.router.hit(x, y) else { return Ok(self.outcome_from_editor(None, None, Vec::new())); };
        let target = self.frame.nodes[(id as usize).saturating_sub(1)].uid.clone();
        let method = find_node(&self.tree, &target).and_then(|n| n.pointer.as_ref()).and_then(|p| p.get("pointerdown")).cloned();
        if let Some(method) = method {
            self.pressed_canvas = Some((target.clone(), x, y));
            self.dispatch_pointer_event(&target, &method, x, y, 0.0, 0.0)
        } else { Ok(self.outcome_from_editor(None, None, Vec::new())) }
    }

    pub fn pointer_move(&mut self, x: f32, y: f32) -> Result<InputOutcome, DynamicError> {
        let hit_uid = self.router.hit(x, y).map(|id| self.frame.nodes[(id as usize).saturating_sub(1)].uid.clone());
        let mut outcome = self.outcome_from_editor(None, None, Vec::new());
        if let Some((target, sx, sy)) = self.pressed_canvas.clone() {
            let method = find_node(&self.tree, &target).and_then(|n| n.pointer.as_ref()).and_then(|p| p.get("pointermove")).cloned();
            if let Some(method) = method { outcome = self.dispatch_pointer_event(&target, &method, x, y, x - sx, y - sy)?; }
            return Ok(outcome);
        }
        if hit_uid != self.hovered_canvas {
            if let Some(prev) = self.hovered_canvas.clone() {
                let method = find_node(&self.tree, &prev).and_then(|n| n.pointer.as_ref()).and_then(|p| p.get("pointerleave")).cloned();
                if let Some(method) = method { outcome = self.dispatch_pointer_event(&prev, &method, x, y, 0.0, 0.0)?; }
            }
            self.hovered_canvas = hit_uid.clone();
            if let Some(target) = hit_uid {
                let method = find_node(&self.tree, &target).and_then(|n| n.pointer.as_ref()).and_then(|p| p.get("pointerenter")).cloned();
                if let Some(method) = method { outcome = self.dispatch_pointer_event(&target, &method, x, y, 0.0, 0.0)?; }
            }
        } else if let Some(target) = hit_uid {
            let method = find_node(&self.tree, &target).and_then(|n| n.pointer.as_ref()).and_then(|p| p.get("pointermove")).cloned();
            if let Some(method) = method { outcome = self.dispatch_pointer_event(&target, &method, x, y, 0.0, 0.0)?; }
        }
        Ok(outcome)
    }

    pub fn pointer_up(&mut self, x: f32, y: f32) -> Result<InputOutcome, DynamicError> {
        let Some((target, sx, sy)) = self.pressed_canvas.take() else { return Ok(self.outcome_from_editor(None, None, Vec::new())); };
        let method = find_node(&self.tree, &target).and_then(|n| n.pointer.as_ref()).and_then(|p| p.get("pointerup")).cloned();
        if let Some(method) = method { self.dispatch_pointer_event(&target, &method, x, y, x - sx, y - sy) } else { Ok(self.outcome_from_editor(None, None, Vec::new())) }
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
        let tree_json = self
            .runtime
            .render_tree_json_in_viewport(&candidate_state_json, self.viewport)?;
        let candidate_tree =
            parse_dynamic_tree(&tree_json).map_err(|e| DynamicError::Tree(e.to_string()))?;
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
        let candidate_damage =
            merge_damage_rects(&raw_damage, self.viewport.width, self.viewport.height);
        let candidate_pixels = if self.scale == 1.0 {
            match rasterize_damage_pixels_with_fonts(
                &candidate_frame.list,
                &self.fonts,
                &self.pixel_frame,
                &candidate_damage,
            ) {
                Ok(pixels) => pixels,
                Err(_) => rasterize_pixels_with_fonts(&candidate_frame.list, &self.fonts)
                    .map_err(|e| DynamicError::Render(format!("candidate raster failed: {e:?}")))?,
            }
        } else {
            rasterize_pixels_with_fonts_scaled(&candidate_frame.list, &self.fonts, self.scale)
                .map_err(|e| DynamicError::Render(format!("candidate raster failed: {e:?}")))?
        };
        let physical_damage = scale_damage_rects(self.scale, &candidate_damage);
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
        self.damage = physical_damage.clone();
        self.patches_applied += 1;
        Ok(FrameOutcome {
            target: target.to_string(),
            seq: new_seq,
            patch: down.patch,
            damage_rects: physical_damage,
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
    a.role != b.role
        || a.style != b.style
        || a.text != b.text
        || a.tap != b.tap
        || a.input != b.input
        || a.canvas != b.canvas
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

#[cfg(test)]
mod scale_tests {
    use super::*;

    const SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({ value: '' })
createPage({
  state,
  methods: { onInput(ev) { state.value = ev.value } },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  return JSON.stringify({
    uid: '1',
    role: 'box',
    style: { width: 300, height: 200, flexDirection: 'column', padding: 8, gap: 4, fill: '#f0f0f0' },
    children: [
      {
        uid: '2',
        role: 'input',
        style: { width: 284, height: 40, flexDirection: 'row', padding: 8, gap: 0, fill: '#ffffff', stroke: '#cccccc', strokeWidth: 1, textColor: '#112233', fontSize: 16 },
        input: { value: s.value, input: 'onInput' },
        children: [],
      },
    ],
  })
}
"#;

    fn viewport() -> ViewportSize {
        ViewportSize {
            width: 300,
            height: 200,
        }
    }

    #[test]
    fn session_scale_two_damage_rect_maps_to_physical_pixels() {
        let mut logical = DynamicSession::load(SCRIPT, viewport()).expect("scale 1 load");
        let mut scaled =
            DynamicSession::load_with_scale(SCRIPT, viewport(), 2.0).expect("scale 2 load");
        assert_eq!(scaled.scale(), 2.0);
        assert_eq!(scaled.viewport(), logical.viewport());
        assert_eq!(scaled.display_list().width, 300);
        assert_eq!(scaled.display_list().height, 200);
        assert_eq!(logical.frame_rgba().len(), 300 * 200 * 4);
        assert_eq!(scaled.frame_rgba().len(), 600 * 400 * 4);

        let logical_tap = logical
            .pointer_tap(20.0, 20.0)
            .expect("logical focus input");
        let scaled_tap = scaled
            .pointer_tap(20.0, 20.0)
            .expect("scaled focus input");
        assert_eq!(logical_tap.focused, scaled_tap.focused);
        let logical_outcome = logical.insert_text("a").expect("logical type");
        let scaled_outcome = scaled.insert_text("a").expect("scaled type");
        assert_eq!(logical_outcome.value, scaled_outcome.value);
        assert!(!logical_outcome.damage_rects.is_empty());
        assert!(!scaled_outcome.damage_rects.is_empty());
        assert_eq!(
            scaled_outcome.damage_rects,
            scale_damage_rects(2.0, &logical_outcome.damage_rects)
        );
        assert_eq!(
            scaled.damage_rects(),
            scaled_outcome.damage_rects.as_slice()
        );
        assert_ne!(
            scaled.damage_rects(),
            logical.damage_rects(),
            "damage rects are physical at scale 2"
        );
    }

    #[test]
    fn session_scale_two_logical_caret_and_ime_area_unchanged() {
        let mut logical = DynamicSession::load(SCRIPT, viewport()).expect("scale 1 load");
        let mut scaled =
            DynamicSession::load_with_scale(SCRIPT, viewport(), 2.0).expect("scale 2 load");
        logical.pointer_tap(20.0, 20.0).expect("logical focus");
        scaled.pointer_tap(20.0, 20.0).expect("scaled focus");
        let logical_caret = logical.input_caret().expect("logical caret");
        let scaled_caret = scaled.input_caret().expect("scaled caret");
        assert!(logical_caret.is_some());
        assert_eq!(logical_caret, scaled_caret, "caret stays logical");
        logical
            .ime_preedit("ni", Some(2))
            .expect("logical preedit");
        scaled.ime_preedit("ni", Some(2)).expect("scaled preedit");
        assert_eq!(
            logical.editor().preedit().map(|p| p.text.as_str()),
            scaled.editor().preedit().map(|p| p.text.as_str())
        );
        assert_eq!(logical.input_caret().expect("caret"), scaled.input_caret().expect("caret"));
        logical.ime_commit("你").expect("logical commit");
        scaled.ime_commit("你").expect("scaled commit");
        assert_eq!(logical.state_json(), scaled.state_json());
        assert_eq!(logical.editor().cursor(), scaled.editor().cursor());
    }
}
