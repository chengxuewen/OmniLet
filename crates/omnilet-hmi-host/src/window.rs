//! Pure windowed-host event state machine.

use omnilet_displaylist::MAX_DIMENSION;
use omnilet_render::RenderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostWindowEvent {
    Resized { width: u32, height: u32 },
    RedrawRequested,
    SurfaceLost,
    SurfaceOutdated,
    CloseRequested,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostAction {
    Configure { width: u32, height: u32 },
    Submit { width: u32, height: u32 },
    RecreateSurface,
    Exit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowError {
    InvalidSize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowState {
    width: u32,
    height: u32,
}

fn valid_size(width: u32, height: u32) -> bool {
    (1..=MAX_DIMENSION).contains(&width) && (1..=MAX_DIMENSION).contains(&height)
}

impl WindowState {
    pub fn new(width: u32, height: u32) -> Result<Self, WindowError> {
        if !valid_size(width, height) {
            return Err(WindowError::InvalidSize);
        }
        Ok(Self { width, height })
    }

    pub fn handle(&mut self, event: HostWindowEvent) -> Result<Vec<HostAction>, WindowError> {
        match event {
            HostWindowEvent::Resized { width, height } => {
                if !valid_size(width, height) {
                    return Err(WindowError::InvalidSize);
                }
                self.width = width;
                self.height = height;
                Ok(vec![
                    HostAction::Configure { width, height },
                    HostAction::Submit { width, height },
                ])
            }
            HostWindowEvent::RedrawRequested => {
                Ok(vec![HostAction::Submit { width: self.width, height: self.height }])
            }
            HostWindowEvent::SurfaceLost => Ok(vec![HostAction::RecreateSurface]),
            HostWindowEvent::SurfaceOutdated => {
                Ok(vec![HostAction::Configure { width: self.width, height: self.height }])
            }
            HostWindowEvent::CloseRequested => Ok(vec![HostAction::Exit]),
        }
    }

    pub fn handle_render_error(&mut self, error: &RenderError) -> Vec<HostAction> {
        match error {
            RenderError::SurfaceLost => vec![HostAction::RecreateSurface],
            RenderError::SurfaceOutdated => {
                vec![HostAction::Configure { width: self.width, height: self.height }]
            }
            _ => Vec::new(),
        }
    }
}
