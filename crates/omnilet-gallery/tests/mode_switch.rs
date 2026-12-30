mod common;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use common::{gallery_hmi_dir, input_uid, node_center};
use omnilet_gallery::backend::build_probe_table;
use omnilet_gallery::mode_router::{ModeRouter, WebBackendPort, to_body_coords};
use omnilet_gallery::native_view::NativeView;
use omnilet_gallery::shell::{AppMode, Shell};
use omnilet_gallery::GalleryError;
use omnilet_hmi_host::editor::EditKey;
use omnilet_hmi_host::host_input::{
    HostImeEvent, HostInputEvent, HostModifiers, HostWindowAction,
};

#[derive(Default)]
struct FakeCalls {
    load_calls: usize,
    pump_calls: usize,
    active_calls: Vec<bool>,
    input_calls: Vec<HostInputEvent>,
    load_fail: bool,
    pump_fail: bool,
    state_counter: i32,
    served: usize,
}

struct FakeWeb {
    calls: Rc<RefCell<FakeCalls>>,
    frame: Option<Vec<u8>>,
    frame_missing: bool,
}

impl FakeWeb {
    fn new() -> (Self, Rc<RefCell<FakeCalls>>) {
        let calls = Rc::new(RefCell::new(FakeCalls {
            served: 3,
            ..Default::default()
        }));
        (
            Self {
                calls: calls.clone(),
                frame: None,
                frame_missing: false,
            },
            calls,
        )
    }

    fn with_frame_missing() -> (Self, Rc<RefCell<FakeCalls>>) {
        let (mut web, calls) = Self::new();
        web.frame_missing = true;
        (web, calls)
    }
}

impl WebBackendPort for FakeWeb {
    fn load(&mut self, _web_dir: &Path) -> Result<(), GalleryError> {
        let calls = self.calls.borrow();
        if calls.load_fail {
            return Err(GalleryError::Web("fake load failed".into()));
        }
        drop(calls);
        self.calls.borrow_mut().load_calls += 1;
        if !self.frame_missing {
            self.frame = Some(vec![0x33u8; 1024 * 712 * 4]);
        }
        Ok(())
    }

    fn pump(&mut self) -> Result<(), GalleryError> {
        let mut calls = self.calls.borrow_mut();
        calls.pump_calls += 1;
        if calls.pump_fail {
            return Err(GalleryError::Web("fake pump failed".into()));
        }
        Ok(())
    }

    fn frame_rgba(&self) -> Option<&[u8]> {
        self.frame.as_deref()
    }

    fn set_active(&mut self, active: bool) -> Result<(), GalleryError> {
        self.calls.borrow_mut().active_calls.push(active);
        Ok(())
    }

    fn handle_input(&mut self, event: HostInputEvent) -> Result<(), GalleryError> {
        let mut calls = self.calls.borrow_mut();
        calls.input_calls.push(event.clone());
        if matches!(event, HostInputEvent::PointerTap { .. }) {
            calls.state_counter += 1;
        }
        Ok(())
    }

    fn served_hits(&self) -> usize {
        self.calls.borrow().served
    }

    fn presentation(&self) -> omnilet_gallery::mode_router::WebPresentation {
        omnilet_gallery::mode_router::WebPresentation::Frame
    }

    fn set_body_bounds(
        &mut self,
        _bounds: omnilet_gallery::shell::UiRect,
    ) -> Result<(), GalleryError> {
        Ok(())
    }

    fn focus(&mut self, _focused: bool) -> Result<(), GalleryError> {
        Ok(())
    }

    fn probe_state(
        &mut self,
    ) -> Result<omnilet_gallery::mode_router::WebProbe, GalleryError> {
        Ok(omnilet_gallery::mode_router::WebProbe {
            loaded: self.frame.is_some(),
            served: self.served_hits(),
            bridge_ok: self.frame.is_some(),
            state: None,
        })
    }

    fn snapshot_rgba(
        &mut self,
    ) -> Result<omnilet_gallery::mode_router::CapturedFrame, GalleryError> {
        let frame = self
            .frame
            .clone()
            .ok_or_else(|| GalleryError::Web("snapshot missing".into()))?;
        Ok(omnilet_gallery::mode_router::CapturedFrame {
            width: 1024,
            height: 712,
            rgba: frame,
        })
    }
}

fn test_shell() -> Shell {
    Shell::new(build_probe_table(
        Ok("vulkan-test".into()),
        Err("no gl".into()),
    ))
}

fn loaded_native() -> NativeView {
    NativeView::load(gallery_hmi_dir()).expect("native load")
}

fn router_with(web: FakeWeb) -> ModeRouter {
    ModeRouter::new(
        test_shell(),
        loaded_native(),
        Box::new(web),
        PathBuf::from("/fake/web"),
    )
}

#[test]
fn mode_switch_round_trip_preserves_independent_state_without_sync() {
    let (web, calls) = FakeWeb::new();
    let mut router = router_with(web);
    let state_button = common::find_tap_uid(router.native().session().tree(), "selectState")
        .expect("state button");
    let (sx, sy) = node_center(router.native().session(), &state_button);
    router
        .route_body_input(HostInputEvent::PointerTap { x: sx, y: sy })
        .expect("tap state");
    let inc_button = common::find_tap_uid(router.native().session().tree(), "incState")
        .expect("inc button");
    let (ix, iy) = node_center(router.native().session(), &inc_button);
    router
        .route_body_input(HostInputEvent::PointerTap { x: ix, y: iy })
        .expect("tap inc");
    let native_before = router.native().state_json().to_string();
    assert!(native_before.contains("\"count\":1"));

    let actions = router.switch_mode(AppMode::Web).expect("switch web");
    assert!(actions.is_empty());
    assert_eq!(router.mode(), AppMode::Web);
    let web_frame = router.active_body_frame();
    assert_eq!(web_frame.len(), 1024 * 712 * 4);
    assert_eq!(web_frame[0], 0x33);
    assert_eq!(
        router.native().state_json(),
        native_before,
        "native state untouched by web switch"
    );

    router
        .route_body_input(HostInputEvent::PointerTap { x: 20.0, y: 20.0 })
        .expect("web tap");
    assert_eq!(calls.borrow().input_calls.len(), 1);
    assert_eq!(calls.borrow().state_counter, 1);
    assert_eq!(router.native().state_json(), native_before);

    router.switch_mode(AppMode::Native).expect("switch native");
    assert_eq!(router.mode(), AppMode::Native);
    let native_frame = router.active_body_frame();
    assert_eq!(native_frame, router.native().frame_rgba());
    assert_eq!(router.native().state_json(), native_before);

    router.switch_mode(AppMode::Web).expect("switch web again");
    assert_eq!(router.mode(), AppMode::Web);
    assert_eq!(calls.borrow().load_calls, 1, "web view stays alive");
    assert_eq!(calls.borrow().state_counter, 1, "web state preserved");
    assert_eq!(
        calls.borrow().active_calls,
        vec![true, false, true],
        "web active focus/visibility toggles each switch"
    );
    assert_eq!(router.native().state_json(), native_before, "no cross-mode sync");
}

#[test]
fn mode_focus_release_on_every_switch_clears_input_and_modifiers() {
    let (web, calls) = FakeWeb::new();
    let mut router = ModeRouter::new(
        test_shell(),
        loaded_native(),
        Box::new(web),
        PathBuf::from("/fake/web"),
    );
    router.native_mut().tap_method("selectInput").expect("input nav");
    let uid = input_uid(router.native().session().tree(), 0).expect("input");
    let (cx, cy) = node_center(router.native().session(), &uid);
    router
        .route_body_input(HostInputEvent::PointerTap { x: cx, y: cy })
        .expect("focus input");
    router
        .route_body_input(HostInputEvent::Key {
            key: None,
            text: Some("x".into()),
            repeat: false,
        })
        .expect("type x");
    router
        .route_body_input(HostInputEvent::Ime(HostImeEvent::Preedit {
            text: "ni".into(),
            cursor: Some(2),
        }))
        .expect("preedit");
    router
        .route_body_input(HostInputEvent::Modifiers(HostModifiers {
            shift: true,
            ..Default::default()
        }))
        .expect("shift down");
    assert!(router.native().ime_allowed());
    assert!(router.native().composing());
    assert!(router.native().modifiers().shift);

    let actions = router.switch_mode(AppMode::Web).expect("switch web");
    assert!(
        actions
            .iter()
            .any(|action| matches!(action, HostWindowAction::SetImeAllowed(false))),
        "leaving native must disable IME visibly through window action"
    );
    assert_eq!(router.native().session().editor().focused_uid(), None);
    assert!(router.native().session().editor().preedit().is_none());
    assert!(!router.native().ime_allowed());
    assert!(!router.native().composing());
    assert_eq!(router.native().modifiers(), HostModifiers::default());
    assert_eq!(calls.borrow().active_calls, vec![true]);

    router.switch_mode(AppMode::Native).expect("switch native");
    assert_eq!(calls.borrow().active_calls, vec![true, false]);
    router.switch_mode(AppMode::Web).expect("switch web 2");
    assert_eq!(calls.borrow().active_calls, vec![true, false, true]);
}

#[test]
fn mode_body_coordinates_and_active_view_only_routing() {
    assert_eq!(to_body_coords(100.0, 80.0), Some((100.0, 24.0)));
    assert_eq!(to_body_coords(0.0, 56.0), Some((0.0, 0.0)));
    assert_eq!(to_body_coords(0.0, 55.9), None);
    assert_eq!(to_body_coords(1024.0, 100.0), None);
    assert_eq!(to_body_coords(-1.0, 100.0), None);
    assert_eq!(to_body_coords(10.0, 768.0), None);

    let (web, calls) = FakeWeb::new();
    let mut router = router_with(web);
    let state_button = common::find_tap_uid(router.native().session().tree(), "selectState")
        .expect("state button");
    let (sx, sy) = node_center(router.native().session(), &state_button);
    router
        .route_body_input(HostInputEvent::PointerTap { x: sx, y: sy })
        .expect("native route");
    assert_eq!(
        common::state_json(router.native().session())["activeSection"],
        "state"
    );
    assert!(calls.borrow().input_calls.is_empty());

    router.switch_mode(AppMode::Web).expect("web mode");
    let native_state = router.native().state_json().to_string();
    router
        .route_body_input(HostInputEvent::Key {
            key: Some(EditKey::Enter),
            text: None,
            repeat: false,
        })
        .expect("web key");
    assert_eq!(calls.borrow().input_calls.len(), 1);
    assert_eq!(router.native().state_json(), native_state);

    router.switch_mode(AppMode::Native).expect("native mode");
    let before = calls.borrow().input_calls.len();
    router
        .route_body_input(HostInputEvent::Key {
            key: Some(EditKey::Enter),
            text: None,
            repeat: false,
        })
        .expect("native key");
    assert_eq!(calls.borrow().input_calls.len(), before);
}

#[test]
fn web_fallback_load_pump_and_frame_failures_keep_native_visible() {
    // Load failure (includes injected boot failure path).
    let (web, calls) = FakeWeb::new();
    calls.borrow_mut().load_fail = true;
    let mut router = router_with(web);
    let err = router.switch_mode(AppMode::Web).expect_err("load fails");
    assert!(matches!(err, GalleryError::Web(_)));
    assert_eq!(router.mode(), AppMode::Native);
    assert!(router.shell().status().contains("Web fallback"));
    assert!(router.shell().status().contains("fake load failed"));
    assert_eq!(
        router.active_body_frame(),
        router.native().frame_rgba()
    );
    router.native_mut().tap_method("selectText").expect("native usable");

    // Pump failure after web was active.
    let (web, calls) = FakeWeb::new();
    let mut router = router_with(web);
    router.switch_mode(AppMode::Web).expect("web starts");
    calls.borrow_mut().pump_fail = true;
    let err = router.pump().expect_err("pump fails");
    assert!(matches!(err, GalleryError::Web(_)));
    assert_eq!(router.mode(), AppMode::Native);
    assert!(router.shell().status().contains("fake pump failed"));
    assert_eq!(calls.borrow().active_calls, vec![true, false]);
    assert_eq!(
        router.active_body_frame(),
        router.native().frame_rgba()
    );

    // Frame loss after web was active.
    let (web, _) = FakeWeb::with_frame_missing();
    let mut router = router_with(web);
    router.switch_mode(AppMode::Web).expect("web starts without frame");
    let frame = router.active_body_frame();
    assert_eq!(frame, router.native().frame_rgba());
    assert_eq!(router.mode(), AppMode::Native);
    assert!(router.shell().status().contains("web frame missing"));
}

#[test]
fn mode_switch_labels_web_backend_and_native_canvas_size() {
    let (web, _calls) = FakeWeb::new();
    let mut router = router_with(web);
    let expected = if cfg!(target_os = "macos") {
        "wkwebview"
    } else {
        "cef-osr"
    };
    assert_eq!(router.web_backend_label(), expected);
    router.switch_mode(AppMode::Web).expect("switch web");
    assert_eq!(router.web_backend_label(), expected);
    router.switch_mode(AppMode::Native).expect("switch native");
    router.native_mut().tap_method("selectGroupCanvas").expect("canvas group");
    router.native_mut().tap_method("selectStress").expect("stress page");
    assert_eq!(router.native().canvas_size(), (760, 320));
    let metrics = r#"{"mode":"web","backend":"browser","width":760,"height":320,"dpr":1,"active":true,"frames":4,"fps":60,"frameMsP50":16,"frameMsP95":18,"workMsP50":2,"workMsP95":3,"renderMsP50":null,"renderMsP95":null,"rasterMsP50":null,"rasterMsP95":null}"#;
    router.native_mut().set_perf_metrics(metrics).expect("inject metrics");
    assert!(router.native_mut().take_perf_reset().expect("page switch reset"));
    assert!(!router.native_mut().take_perf_reset().expect("reset clears once"));
}
