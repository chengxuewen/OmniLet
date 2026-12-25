//! Logical host input router over layout hit regions.

use omnilet_hmi_render::input::hit_test;
use omnilet_hmi_render::layout::HitRegion;

#[derive(Debug, Clone)]
pub struct InputRouter {
    hits: Vec<HitRegion>,
    pressed: Option<u32>,
}

impl InputRouter {
    pub fn new(hits: Vec<HitRegion>) -> Self {
        Self { hits, pressed: None }
    }

    pub fn replace_hits(&mut self, hits: Vec<HitRegion>) {
        self.hits = hits;
        self.pressed = None;
    }

    pub fn down(&mut self, x: f32, y: f32) -> Option<u32> {
        let hit = hit_test(&self.hits, x, y);
        self.pressed = hit;
        hit
    }

    pub fn up(&mut self, x: f32, y: f32) -> Option<u32> {
        let armed = self.pressed.take();
        let hit = hit_test(&self.hits, x, y);
        match (armed, hit) {
            (Some(pressed), Some(released)) if pressed == released => Some(pressed),
            _ => None,
        }
    }

    pub fn cancel(&mut self) {
        self.pressed = None;
    }

    pub fn pressed(&self) -> Option<u32> {
        self.pressed
    }
}
