use omnilet_displaylist::{Color, DEFAULT_FONT_ID, DisplayList, NodeRole, Op, Rect, encode};
use omnilet_hmi_host::gpu::GpuRenderer;
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::renderer::FrameMode;
use omnilet_render::{RenderCommands, Renderer};

pub(crate) fn find_input_value<'a>(
    node: &'a omnilet_hmi_render::dynamic::DynamicNode,
    uid: &str,
) -> Option<&'a str> {
    if node.uid == uid {
        return node.input.as_ref().map(|input| input.value.as_str());
    }
    node.children
        .iter()
        .find_map(|child| find_input_value(child, uid))
}

pub(crate) fn submit_edit_partial(
    session: &DynamicSession,
    renderer: &mut GpuRenderer,
) -> Result<Option<FrameMode>, String> {
    let bytes = encode(session.display_list()).map_err(|error| format!("edit encode={error:?}"))?;
    session.report_damage_to(renderer);
    renderer
        .submit(RenderCommands { payload: &bytes })
        .map_err(|error| format!("edit submit={error:?}"))?;
    Ok(renderer.last_mode())
}

pub(crate) fn submit_edit_step(
    session: &DynamicSession,
    renderer: &mut Option<GpuRenderer>,
    partial_steps: &mut u32,
) -> Result<(), String> {
    let renderer = renderer
        .as_mut()
        .ok_or_else(|| "renderer missing".to_owned())?;
    if submit_edit_partial(session, renderer)? == Some(FrameMode::Partial) {
        *partial_steps += 1;
    }
    Ok(())
}

pub(crate) fn edit_center(session: &DynamicSession, uid: &str) -> Result<(f32, f32), String> {
    let rect = session
        .frame()
        .nodes
        .iter()
        .find(|node| node.uid == uid)
        .ok_or_else(|| format!("edit missing node {uid}"))?
        .rect;
    Ok((
        rect.x as f32 + rect.width as f32 / 2.0,
        rect.y as f32 + rect.height as f32 / 2.0,
    ))
}

pub(crate) fn fixture(width: u32, height: u32) -> DisplayList {
    DisplayList {
        width,
        height,
        ops: vec![
            Op::Clear {
                color: Color {
                    r: 255,
                    g: 255,
                    b: 255,
                    a: 255,
                },
            },
            Op::FillRect {
                rect: Rect {
                    x: 0.0,
                    y: 0.0,
                    width: width as f32,
                    height: height as f32,
                },
                color: Color {
                    r: 20,
                    g: 40,
                    b: 60,
                    a: 255,
                },
            },
            Op::PushNode {
                id: 1,
                role: NodeRole::Box,
            },
            Op::FillRect {
                rect: Rect {
                    x: 8.0,
                    y: 8.0,
                    width: 120.0,
                    height: 40.0,
                },
                color: Color {
                    r: 200,
                    g: 200,
                    b: 200,
                    a: 255,
                },
            },
            Op::PushNode {
                id: 2,
                role: NodeRole::Text,
            },
            Op::DrawTextV3 {
                rect: Rect {
                    x: 16.0,
                    y: 16.0,
                    width: 120.0,
                    height: 32.0,
                },
                color: Color {
                    r: 0,
                    g: 0,
                    b: 0,
                    a: 255,
                },
                font_size: 14.0,
                font: DEFAULT_FONT_ID.into(),
                text: "hi 你好".into(),
            },
            Op::PopNode,
            Op::PopNode,
        ],
    }
}
