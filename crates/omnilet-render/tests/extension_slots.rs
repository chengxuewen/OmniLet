use omnilet_render::{
    DamageRect, DamageReport, RenderCommands, RenderError, Renderer, SurfaceHandle, SurfaceSize,
};

struct MinimalRenderer;

impl Renderer for MinimalRenderer {
    fn attach(&mut self, _surface: SurfaceHandle) -> Result<(), RenderError> {
        Ok(())
    }
    fn submit(&mut self, _commands: RenderCommands<'_>) -> Result<(), RenderError> {
        Ok(())
    }
    fn report_damage(&mut self, _damage: DamageReport) {}
}

#[test]
fn frozen_three_ops_unchanged_and_default_slots_are_optional() {
    let mut r: Box<dyn Renderer> = Box::new(MinimalRenderer);
    r.attach(SurfaceHandle(Box::new(()))).expect("attach");
    r.submit(RenderCommands { payload: &[] }).expect("submit");
    r.report_damage(DamageReport { full_redraw: false });
    r.resize(SurfaceSize { width: 8, height: 8 }).expect("default resize");
    r.detach().expect("default detach");
    r.device_lost().expect("default device_lost");
    r.report_damage_rects(&[DamageRect { x: 0, y: 0, width: 2, height: 2 }]);
}
