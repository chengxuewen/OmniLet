//! D7 editing smoke stage extracted from window_smoke to keep the example under 800 lines.
use omnilet_displaylist::encode;
use omnilet_hmi_host::gpu::GpuRenderer;
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::ViewportSize;
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::{FrameMode, rasterize_pixels_with_fonts};
use omnilet_render::{DamageReport, RenderCommands, Renderer};

use crate::edit_helpers::{edit_center, find_input_value, submit_edit_step};

pub(crate) fn edit_smoke(renderer: &mut Option<GpuRenderer>, script: &str) -> Result<(), String> {
    let mut session = DynamicSession::load(
        script,
        ViewportSize {
            width: 360,
            height: 240,
        },
    )
    .map_err(|error| format!("edit load={error}"))?;
    let initial_bytes =
        encode(session.display_list()).map_err(|error| format!("edit initial encode={error:?}"))?;
    {
        let renderer = renderer
            .as_mut()
            .ok_or_else(|| "renderer missing".to_owned())?;
        renderer.report_damage(DamageReport { full_redraw: true });
        renderer
            .submit(RenderCommands {
                payload: &initial_bytes,
            })
            .map_err(|error| format!("edit initial submit={error:?}"))?;
    }
    let stats_before = renderer
        .as_ref()
        .ok_or_else(|| "renderer missing".to_owned())?
        .stats();
    let full_before = stats_before.full;
    let partial_before = stats_before.partial;
    let mut partial_steps = 0u32;

    let (x, y) = edit_center(&session, "2")?;
    let focus = session
        .pointer_tap(x, y)
        .map_err(|error| format!("edit focus={error}"))?;
    if focus.focused.as_deref() != Some("2") {
        return Err(format!("edit focus target={:?}", focus.focused));
    }
    submit_edit_step(&session, renderer, &mut partial_steps)?;

    session
        .insert_text("ab")
        .map_err(|error| format!("edit insert ab={error}"))?;
    submit_edit_step(&session, renderer, &mut partial_steps)?;

    session
        .ime_preedit("ni", None)
        .map_err(|error| format!("edit preedit={error}"))?;
    let preedit_before_commit = session.editor().preedit().is_some();
    submit_edit_step(&session, renderer, &mut partial_steps)?;

    session
        .ime_commit("\u{4f60}")
        .map_err(|error| format!("edit ime commit={error}"))?;
    let preedit_after_commit = session.editor().preedit().is_none();
    submit_edit_step(&session, renderer, &mut partial_steps)?;

    session
        .handle_key(omnilet_hmi_host::editor::EditKey::Backspace)
        .map_err(|error| format!("edit backspace={error}"))?;
    submit_edit_step(&session, renderer, &mut partial_steps)?;

    session
        .insert_text("c")
        .map_err(|error| format!("edit insert c={error}"))?;
    submit_edit_step(&session, renderer, &mut partial_steps)?;

    session
        .handle_key(omnilet_hmi_host::editor::EditKey::Tab)
        .map_err(|error| format!("edit tab={error}"))?;
    submit_edit_step(&session, renderer, &mut partial_steps)?;

    session
        .handle_key(omnilet_hmi_host::editor::EditKey::Enter)
        .map_err(|error| format!("edit enter={error}"))?;
    submit_edit_step(&session, renderer, &mut partial_steps)?;

    let focused = session
        .editor()
        .focused_uid()
        .ok_or_else(|| "edit focused uid missing".to_owned())?;
    let first = find_input_value(session.tree(), "2")
        .ok_or_else(|| "edit first input missing".to_owned())?;
    let state_json: serde_json::Value = serde_json::from_str(session.state_json())
        .map_err(|error| format!("edit state parse={error}"))?;
    let input_calls = state_json["inputCalls"].as_u64().unwrap_or(0);
    let confirm_calls = state_json["confirmCalls"].as_u64().unwrap_or(0);
    let ime_commits = u32::from(preedit_before_commit && preedit_after_commit);
    if focused != "3"
        || first != "abc"
        || input_calls != 4
        || confirm_calls != 1
        || ime_commits != 1
    {
        return Err(format!(
            "edit focus={focused} first={first} input={input_calls} confirm={confirm_calls} ime={ime_commits}"
        ));
    }
    let full = rasterize_pixels_with_fonts(session.display_list(), &FontRegistry::new())
        .map_err(|error| format!("edit full raster={error:?}"))?;
    if session.frame_rgba() != full.rgba.as_slice() {
        return Err("edit session pixels differ from full raster".to_owned());
    }
    let renderer = renderer
        .as_ref()
        .ok_or_else(|| "renderer missing".to_owned())?;
    if renderer.last_mode() != Some(FrameMode::Partial) {
        return Err(format!("edit final mode={:?}", renderer.last_mode()));
    }
    let stats = renderer.stats();
    if partial_steps == 0 || stats.full != full_before || stats.partial <= partial_before {
        return Err(format!(
            "edit partial={partial_steps} partial_delta={} full_delta={}",
            stats.partial - partial_before,
            stats.full - full_before
        ));
    }
    println!(
        "EDIT_SMOKE focus={focused} first={first} input={input_calls} confirm={confirm_calls} ime={ime_commits}"
    );
    Ok(())
}
