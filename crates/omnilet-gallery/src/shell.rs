//! Native top control bar, hit testing and window frame composition.

use omnilet_displaylist::{Color, DisplayList, Op, Rect};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::{
    rasterize_pixels_with_fonts, rasterize_pixels_with_fonts_scaled,
};

use crate::backend::{BackendEntry, BackendKind, WebEngineEntry, initial_backend};

pub const WINDOW_WIDTH: u32 = 1024;
pub const WINDOW_HEIGHT: u32 = 768;
pub const TOP_BAR_HEIGHT: u32 = 56;
pub const BODY_WIDTH: u32 = 1024;
pub const BODY_HEIGHT: u32 = 712;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl UiRect {
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= f64::from(self.x)
            && x < f64::from(self.x) + f64::from(self.width)
            && y >= f64::from(self.y)
            && y < f64::from(self.y) + f64::from(self.height)
    }

    fn display_rect(&self) -> Rect {
        Rect {
            x: self.x as f32,
            y: self.y as f32,
            width: self.width as f32,
            height: self.height as f32,
        }
    }
}

pub const NATIVE_BUTTON: UiRect = UiRect::new(12, 8, 100, 40);
pub const WEB_BUTTON: UiRect = UiRect::new(120, 8, 100, 40);
pub const BACKEND_BUTTON: UiRect = UiRect::new(228, 8, 220, 40);
pub const ENGINE_BUTTON: UiRect = UiRect::new(456, 8, 220, 40);
pub const OVERLAY_START_Y: i32 = 64;
pub const OVERLAY_ROW_HEIGHT: i32 = 44;
pub const OVERLAY_PANEL_X: i32 = 228;
pub const ENGINE_OVERLAY_PANEL_X: i32 = 456;
pub const OVERLAY_PANEL_WIDTH: u32 = 420;
pub const OVERLAY_ENTRY_X: i32 = 236;
pub const ENGINE_OVERLAY_ENTRY_X: i32 = 464;
pub const OVERLAY_ENTRY_WIDTH: u32 = 404;
pub const OVERLAY_ENTRY_HEIGHT: u32 = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Native,
    Web,
}

impl AppMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Native => "Native",
            Self::Web => "Web",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellHit {
    TopBar,
    NativeButton,
    WebButton,
    BackendButton,
    BackendEntry(usize),
    EngineButton,
    EngineEntry(usize),
    OverlayOutside,
    Body,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OverlayKind {
    None,
    Backend,
    Engine,
}

#[derive(Debug, Clone)]
pub struct Shell {
    mode: AppMode,
    entries: Vec<BackendEntry>,
    active_backend: Option<String>,
    web_engines: Vec<WebEngineEntry>,
    active_engine: Option<String>,
    overlay: OverlayKind,
    status: String,
}

fn rgba(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
}

impl Shell {
    pub fn new(entries: Vec<BackendEntry>) -> Self {
        let active_backend = initial_backend(&entries).map(|entry| entry.id.clone());
        Self {
            mode: AppMode::Native,
            entries,
            active_backend,
            web_engines: Vec::new(),
            active_engine: None,
            overlay: OverlayKind::None,
            status: String::new(),
        }
    }

    pub fn web_engines(&self) -> &[WebEngineEntry] {
        &self.web_engines
    }

    pub fn set_web_engines(&mut self, engines: Vec<WebEngineEntry>) {
        self.web_engines = engines;
        if self
            .active_engine
            .as_deref()
            .is_some_and(|id| self.web_engines.iter().any(|entry| entry.id == id && entry.enabled))
        {
            return;
        }
        self.active_engine = self
            .web_engines
            .iter()
            .find(|entry| entry.enabled && entry.is_default())
            .or_else(|| self.web_engines.iter().find(|entry| entry.enabled))
            .map(|entry| entry.id.clone());
    }

    pub fn active_engine_id(&self) -> Option<&str> {
        self.active_engine.as_deref()
    }

    pub fn active_engine_label(&self) -> &str {
        self.active_engine
            .as_deref()
            .and_then(|id| self.web_engines.iter().find(|entry| entry.id == id))
            .map(|entry| entry.label.as_str())
            .unwrap_or("none")
    }

    /// Select an enabled web engine; disabled or unknown ids are rejected.
    pub fn select_engine(&mut self, id: &str) -> bool {
        let Some(entry) = self.web_engines.iter().find(|entry| entry.id == id) else {
            return false;
        };
        if !entry.enabled {
            return false;
        }
        self.active_engine = Some(entry.id.clone());
        true
    }

    pub fn backend_overlay_open(&self) -> bool {
        self.overlay == OverlayKind::Backend
    }

    pub fn engine_overlay_open(&self) -> bool {
        self.overlay == OverlayKind::Engine
    }

    pub fn set_engine_overlay_open(&mut self, open: bool) {
        self.overlay = if open {
            OverlayKind::Engine
        } else {
            OverlayKind::None
        };
    }

    pub fn toggle_engine_overlay(&mut self) {
        self.overlay = if self.overlay == OverlayKind::Engine {
            OverlayKind::None
        } else {
            OverlayKind::Engine
        };
    }

    pub fn mode(&self) -> AppMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: AppMode) {
        self.mode = mode;
    }

    pub fn entries(&self) -> &[BackendEntry] {
        &self.entries
    }

    pub fn active_backend_id(&self) -> Option<&str> {
        self.active_backend.as_deref()
    }

    pub fn active_backend_label(&self) -> &str {
        self.active_backend
            .as_deref()
            .and_then(|id| self.entries.iter().find(|entry| entry.id == id))
            .map(|entry| entry.label.as_str())
            .unwrap_or("none")
    }

    pub fn overlay_open(&self) -> bool {
        self.overlay != OverlayKind::None
    }

    pub fn set_overlay_open(&mut self, open: bool) {
        self.overlay = if open {
            OverlayKind::Backend
        } else {
            OverlayKind::None
        };
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn set_status(&mut self, status: impl Into<String>) {
        self.status = status.into();
    }

    /// Select an enabled native backend; unavailable or web entries are rejected.
    pub fn select_backend(&mut self, id: &str) -> bool {
        let Some(entry) = self.entries.iter().find(|entry| entry.id == id) else {
            return false;
        };
        if !entry.enabled || entry.kind != BackendKind::Native {
            return false;
        }
        self.active_backend = Some(entry.id.clone());
        true
    }

    pub fn overlay_panel_rect(&self) -> Option<UiRect> {
        match self.overlay {
            OverlayKind::None => None,
            OverlayKind::Backend => {
                let height = 16 + self.entries.len() as u32 * OVERLAY_ROW_HEIGHT as u32;
                Some(UiRect::new(
                    OVERLAY_PANEL_X,
                    TOP_BAR_HEIGHT as i32,
                    OVERLAY_PANEL_WIDTH,
                    height,
                ))
            }
            OverlayKind::Engine => {
                let height = 16 + self.web_engines.len() as u32 * OVERLAY_ROW_HEIGHT as u32;
                Some(UiRect::new(
                    ENGINE_OVERLAY_PANEL_X,
                    TOP_BAR_HEIGHT as i32,
                    OVERLAY_PANEL_WIDTH,
                    height,
                ))
            }
        }
    }

    pub fn overlay_entry_rect(&self, index: usize) -> UiRect {
        UiRect::new(
            OVERLAY_ENTRY_X,
            OVERLAY_START_Y + index as i32 * OVERLAY_ROW_HEIGHT,
            OVERLAY_ENTRY_WIDTH,
            OVERLAY_ENTRY_HEIGHT,
        )
    }

    pub fn engine_overlay_entry_rect(&self, index: usize) -> UiRect {
        UiRect::new(
            ENGINE_OVERLAY_ENTRY_X,
            OVERLAY_START_Y + index as i32 * OVERLAY_ROW_HEIGHT,
            OVERLAY_ENTRY_WIDTH,
            OVERLAY_ENTRY_HEIGHT,
        )
    }

    pub fn hit_test(&self, x: f64, y: f64) -> ShellHit {
        if NATIVE_BUTTON.contains(x, y) {
            return ShellHit::NativeButton;
        }
        if WEB_BUTTON.contains(x, y) {
            return ShellHit::WebButton;
        }
        if BACKEND_BUTTON.contains(x, y) {
            return ShellHit::BackendButton;
        }
        if ENGINE_BUTTON.contains(x, y) {
            return ShellHit::EngineButton;
        }
        if y < f64::from(TOP_BAR_HEIGHT) {
            return ShellHit::TopBar;
        }
        match self.overlay {
            OverlayKind::Backend => {
                for index in 0..self.entries.len() {
                    if self.overlay_entry_rect(index).contains(x, y) {
                        return ShellHit::BackendEntry(index);
                    }
                }
                return ShellHit::OverlayOutside;
            }
            OverlayKind::Engine => {
                for index in 0..self.web_engines.len() {
                    if self.engine_overlay_entry_rect(index).contains(x, y) {
                        return ShellHit::EngineEntry(index);
                    }
                }
                return ShellHit::OverlayOutside;
            }
            OverlayKind::None => ShellHit::Body,
        }
    }

    fn text(ops: &mut Vec<Op>, rect: UiRect, color: Color, font_size: f32, text: &str) {
        if text.is_empty() {
            return;
        }
        ops.push(Op::DrawTextV3 {
            rect: rect.display_rect(),
            color,
            font_size,
            font: "default".to_string(),
            text: text.to_string(),
        });
    }

    /// Render the shell layer as a 1024x768 RGBA frame (top bar + optional overlay).
    pub fn render_frame(&self, fonts: &FontRegistry) -> Result<Vec<u8>, String> {
        self.render_frame_scaled(fonts, 1.0)
    }

    /// Render the shell layer at a physical backing scale (logical 1024x768 layout).
    pub fn render_frame_scaled(
        &self,
        fonts: &FontRegistry,
        scale: f32,
    ) -> Result<Vec<u8>, String> {
        if !scale.is_finite() || scale <= 0.0 {
            return Err("invalid scale factor".to_string());
        }
        let mut ops = vec![Op::Clear {
            color: rgba(0, 0, 0),
        }];
        ops.push(Op::FillRect {
            rect: Rect {
                x: 0.0,
                y: 0.0,
                width: WINDOW_WIDTH as f32,
                height: TOP_BAR_HEIGHT as f32,
            },
            color: rgba(17, 24, 39),
        });
        let native_color = if self.mode == AppMode::Native {
            rgba(37, 99, 235)
        } else {
            rgba(55, 65, 81)
        };
        let web_color = if self.mode == AppMode::Web {
            rgba(37, 99, 235)
        } else {
            rgba(55, 65, 81)
        };
        for (rect, color) in [(NATIVE_BUTTON, native_color), (WEB_BUTTON, web_color)] {
            ops.push(Op::FillRect {
                rect: rect.display_rect(),
                color,
            });
        }
        ops.push(Op::FillRect {
            rect: BACKEND_BUTTON.display_rect(),
            color: rgba(55, 65, 81),
        });
        ops.push(Op::FillRect {
            rect: ENGINE_BUTTON.display_rect(),
            color: rgba(55, 65, 81),
        });
        for (rect, label, color) in [
            (NATIVE_BUTTON, "Native", rgba(255, 255, 255)),
            (WEB_BUTTON, "Web", rgba(255, 255, 255)),
        ] {
            let text_rect = UiRect::new(rect.x + 14, rect.y + 12, rect.width - 28, 20);
            Self::text(&mut ops, text_rect, color, 14.0, label);
        }
        let backend_label = format!("Backend: {}", self.active_backend_label());
        Self::text(
            &mut ops,
            UiRect::new(BACKEND_BUTTON.x + 12, BACKEND_BUTTON.y + 12, 196, 20),
            rgba(255, 255, 255),
            14.0,
            &backend_label,
        );
        let engine_label = format!("Engine: {}", self.active_engine_label());
        Self::text(
            &mut ops,
            UiRect::new(ENGINE_BUTTON.x + 12, ENGINE_BUTTON.y + 12, 196, 20),
            rgba(255, 255, 255),
            14.0,
            &engine_label,
        );
        if !self.status.is_empty() {
            Self::text(
                &mut ops,
                UiRect::new(684, 16, 328, 24),
                rgba(251, 191, 36),
                14.0,
                &self.status,
            );
        }
        if let Some(panel) = self.overlay_panel_rect() {
            ops.push(Op::FillRect {
                rect: panel.display_rect(),
                color: rgba(31, 41, 55),
            });
            ops.push(Op::StrokeRect {
                rect: panel.display_rect(),
                color: rgba(75, 85, 99),
                width: 1.0,
            });
        }
        match self.overlay {
            OverlayKind::Backend => {
                for (index, entry) in self.entries.iter().enumerate() {
                    let rect = self.overlay_entry_rect(index);
                    ops.push(Op::FillRect {
                        rect: rect.display_rect(),
                        color: if entry.enabled {
                            rgba(55, 65, 81)
                        } else {
                            rgba(17, 24, 39)
                        },
                    });
                    let label_color = if entry.enabled {
                        rgba(255, 255, 255)
                    } else {
                        rgba(156, 163, 175)
                    };
                    Self::text(
                        &mut ops,
                        UiRect::new(rect.x + 12, rect.y + 11, 140, 20),
                        label_color,
                        14.0,
                        &entry.label,
                    );
                    if !entry.enabled {
                        Self::text(
                            &mut ops,
                            UiRect::new(rect.x + 160, rect.y + 12, 236, 18),
                            rgba(248, 113, 113),
                            11.0,
                            &entry.reason,
                        );
                    }
                }
            }
            OverlayKind::Engine => {
                for (index, entry) in self.web_engines.iter().enumerate() {
                    let rect = self.engine_overlay_entry_rect(index);
                    ops.push(Op::FillRect {
                        rect: rect.display_rect(),
                        color: if entry.enabled {
                            rgba(55, 65, 81)
                        } else {
                            rgba(17, 24, 39)
                        },
                    });
                    let label_color = if entry.enabled {
                        rgba(255, 255, 255)
                    } else {
                        rgba(156, 163, 175)
                    };
                    Self::text(
                        &mut ops,
                        UiRect::new(rect.x + 12, rect.y + 11, 140, 20),
                        label_color,
                        14.0,
                        &entry.label,
                    );
                    if !entry.enabled {
                        Self::text(
                            &mut ops,
                            UiRect::new(rect.x + 160, rect.y + 12, 236, 18),
                            rgba(248, 113, 113),
                            11.0,
                            &entry.reason,
                        );
                    }
                }
            }
            OverlayKind::None => {}
        }
        let list = DisplayList {
            width: WINDOW_WIDTH,
            height: WINDOW_HEIGHT,
            ops,
        };
        let pixels = if scale == 1.0 {
            rasterize_pixels_with_fonts(&list, fonts)
        } else {
            rasterize_pixels_with_fonts_scaled(&list, fonts, scale)
        }
        .map_err(|error| format!("shell raster failed: {error:?}"))?;
        Ok(pixels.rgba)
    }

    /// Compose the native shell top bar/overlay with the active body frame at y=56.
    pub fn compose_frame(
        &self,
        shell_frame: &[u8],
        body_rgba: &[u8],
    ) -> Result<Vec<u8>, String> {
        self.compose_frame_scaled(shell_frame, body_rgba, 1.0)
    }

    /// Compose shell (top bar + optional overlay) with a physical-scale body frame.
    pub fn compose_frame_scaled(
        &self,
        shell_frame: &[u8],
        body_rgba: &[u8],
        scale: f32,
    ) -> Result<Vec<u8>, String> {
        if !scale.is_finite() || scale <= 0.0 {
            return Err("invalid scale factor".to_string());
        }
        let phys = |logical: u32| -> usize { (f64::from(logical) * f64::from(scale)).round() as usize };
        let width = phys(WINDOW_WIDTH);
        let height = phys(WINDOW_HEIGHT);
        let body_width = phys(BODY_WIDTH);
        let body_height = phys(BODY_HEIGHT);
        let top = phys(TOP_BAR_HEIGHT);
        let shell_len = width * height * 4;
        let body_len = body_width * body_height * 4;
        if shell_frame.len() != shell_len {
            return Err(format!(
                "shell frame length {} != {shell_len}",
                shell_frame.len()
            ));
        }
        if body_rgba.len() != body_len {
            return Err(format!(
                "body frame length {} != {body_len}",
                body_rgba.len()
            ));
        }
        let width_bytes = width * 4;
        let mut out = vec![0u8; shell_len];
        let top_bytes = top * width_bytes;
        out[..top_bytes].copy_from_slice(&shell_frame[..top_bytes]);
        out[top_bytes..].copy_from_slice(body_rgba);
        if let Some(panel) = self.overlay_panel_rect() {
            let x_start = phys(panel.x.max(0) as u32).min(width);
            let x_end = (phys((panel.x.max(0) as u32) + panel.width)).min(width);
            let y_start = phys(panel.y.max(0) as u32).min(height);
            let y_end = phys((panel.y.max(0) as u32) + panel.height).min(height);
            for y in y_start..y_end {
                let row = y * width_bytes;
                out[row + x_start * 4..row + x_end * 4]
                    .copy_from_slice(&shell_frame[row + x_start * 4..row + x_end * 4]);
            }
        }
        Ok(out)
    }
}

/// Interactive ready line; mac includes the backing scale, Linux stays unchanged.
pub fn ready_line(scale: f32, backend: &str) -> String {
    #[cfg(target_os = "macos")]
    {
        format!(
            "GALLERY_READY mode=native size={WINDOW_WIDTH}x{WINDOW_HEIGHT} scale={} backend={backend}",
            crate::format_scale(scale)
        )
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = scale;
        format!(
            "GALLERY_READY mode=native size={WINDOW_WIDTH}x{WINDOW_HEIGHT} backend={backend}"
        )
    }
}
