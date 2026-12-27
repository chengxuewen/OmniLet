//! D3/D8 baseline smoke checks kept separate to bound window_smoke size.
use omnilet_displaylist::{DEFAULT_FONT_ID, Op, Rect};
use omnilet_hmi_host::accessibility::snapshot;
use omnilet_hmi_host::ime::ImeState;
use omnilet_hmi_host::input::InputRouter;
use omnilet_hmi_render::layout::HitRegion;

use crate::edit_helpers::fixture;

pub(crate) fn input_smoke() -> Result<(), String> {
    let mut router = InputRouter::new(vec![HitRegion {
        id: 2,
        rect: Rect {
            x: 0.0,
            y: 0.0,
            width: 40.0,
            height: 20.0,
        },
    }]);
    let down = router.down(15.0, 5.0);
    let active = router.up(15.0, 5.0);
    let Some(active_id) = active else {
        return Err(format!("input down={down:?} active={active:?}"));
    };
    if down != Some(active_id) {
        return Err(format!("input down={down:?} active={active:?}"));
    }
    let mut ime = ImeState::new();
    let committed = ime.commit("hi").map_err(|error| format!("ime={error:?}"))?;
    let ime_bytes = committed.map(|text| text.len()).unwrap_or(0);
    if ime_bytes != 2 {
        return Err(format!("ime_bytes={ime_bytes}"));
    }
    println!("INPUT_SMOKE active={active_id} ime_bytes={ime_bytes}");
    Ok(())
}

pub(crate) fn a11y_smoke(width: u32, height: u32) -> Result<(), String> {
    let list = fixture(width, height);
    let expected = list
        .ops
        .iter()
        .filter(|op| matches!(op, Op::PushNode { .. }))
        .count();
    let nodes = snapshot(&list).map_err(|error| format!("a11y={error:?}"))?;
    if nodes.len() != expected {
        return Err(format!("a11y nodes={} expected={expected}", nodes.len()));
    }
    println!("A11Y_SMOKE nodes={}", nodes.len());
    Ok(())
}

pub(crate) fn font_smoke(width: u32, height: u32) -> Result<(), String> {
    let list = fixture(width, height);
    let has_default_v3 = list.ops.iter().any(|op| {
        matches!(
            op,
            Op::DrawTextV3 { font, text, .. }
                if font == DEFAULT_FONT_ID && text == "hi 你好"
        )
    });
    if !has_default_v3 {
        return Err("fixture missing default v3 text".to_owned());
    }
    println!("FONT_SMOKE font={DEFAULT_FONT_ID}");
    Ok(())
}
