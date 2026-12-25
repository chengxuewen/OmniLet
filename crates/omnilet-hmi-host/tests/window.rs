use omnilet_hmi_host::window::{
    HostAction, HostWindowEvent, WindowError, WindowState,
};
use omnilet_render::RenderError;

#[test]
fn resize_configures_and_submits_new_size() {
    let mut state = WindowState::new(320, 240).expect("state");
    assert_eq!(
        state.handle(HostWindowEvent::Resized { width: 360, height: 240 }).unwrap(),
        vec![
            HostAction::Configure { width: 360, height: 240 },
            HostAction::Submit { width: 360, height: 240 },
        ]
    );
    assert_eq!(
        state.handle(HostWindowEvent::RedrawRequested).unwrap(),
        vec![HostAction::Submit { width: 360, height: 240 }]
    );
}

#[test]
fn invalid_resize_is_rejected_without_mutating_state() {
    let mut state = WindowState::new(320, 240).expect("state");
    assert_eq!(
        state.handle(HostWindowEvent::Resized { width: 0, height: 240 }),
        Err(WindowError::InvalidSize)
    );
    assert_eq!(
        state.handle(HostWindowEvent::RedrawRequested).unwrap(),
        vec![HostAction::Submit { width: 320, height: 240 }]
    );
}

#[test]
fn surface_loss_recreates_and_outdated_reconfigures() {
    let mut state = WindowState::new(320, 240).expect("state");
    assert_eq!(
        state.handle(HostWindowEvent::SurfaceLost).unwrap(),
        vec![HostAction::RecreateSurface]
    );
    assert_eq!(
        state.handle(HostWindowEvent::SurfaceOutdated).unwrap(),
        vec![HostAction::Configure { width: 320, height: 240 }]
    );
}

#[test]
fn handle_render_error_maps_surface_lost_and_outdated() {
    let mut state = WindowState::new(320, 240).expect("state");
    assert_eq!(
        state.handle_render_error(&RenderError::SurfaceLost),
        vec![HostAction::RecreateSurface]
    );
    assert_eq!(
        state.handle_render_error(&RenderError::SurfaceOutdated),
        vec![HostAction::Configure { width: 320, height: 240 }]
    );
    assert!(state.handle_render_error(&RenderError::CommandsRejected("bad")).is_empty());
    assert!(state.handle_render_error(&RenderError::AttachFailed("bad")).is_empty());
}

#[test]
fn close_requested_emits_exit() {
    let mut state = WindowState::new(320, 240).expect("state");
    assert_eq!(
        state.handle(HostWindowEvent::CloseRequested).unwrap(),
        vec![HostAction::Exit]
    );
}

#[test]
fn new_rejects_zero_or_oversized_dimensions() {
    assert_eq!(WindowState::new(0, 240), Err(WindowError::InvalidSize));
    assert_eq!(WindowState::new(320, 0), Err(WindowError::InvalidSize));
    assert_eq!(
        WindowState::new(omnilet_displaylist::MAX_DIMENSION + 1, 240),
        Err(WindowError::InvalidSize)
    );
    assert_eq!(
        WindowState::new(320, omnilet_displaylist::MAX_DIMENSION + 1),
        Err(WindowError::InvalidSize)
    );
}
