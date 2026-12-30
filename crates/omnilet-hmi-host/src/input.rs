//! Logical host input router over layout hit regions.

use omnilet_hmi_render::input::HitIndex;
use omnilet_hmi_render::layout::HitRegion;

#[derive(Debug, Clone)]
pub struct InputRouter {
    hits: Vec<HitRegion>,
    index: Option<HitIndex>,
    pressed: Option<u32>,
}

impl InputRouter {
    pub fn new(hits: Vec<HitRegion>) -> Self {
        Self {
            hits,
            index: None,
            pressed: None,
        }
    }

    pub fn replace_hits(&mut self, hits: Vec<HitRegion>) {
        self.hits = hits;
        self.index = None;
        self.pressed = None;
    }

    fn query(&mut self, x: f32, y: f32) -> Option<u32> {
        if self.index.is_none() {
            self.index = Some(HitIndex::new(&self.hits));
        }
        self.index
            .as_ref()
            .and_then(|index| index.hit_test(x, y))
    }

    pub fn hit(&mut self, x: f32, y: f32) -> Option<u32> {
        self.query(x, y)
    }

    pub fn down(&mut self, x: f32, y: f32) -> Option<u32> {
        let hit = self.query(x, y);
        self.pressed = hit;
        hit
    }

    pub fn up(&mut self, x: f32, y: f32) -> Option<u32> {
        let armed = self.pressed.take();
        let hit = self.query(x, y);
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
