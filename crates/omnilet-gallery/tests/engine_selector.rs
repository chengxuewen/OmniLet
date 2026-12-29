mod common;

use omnilet_gallery::backend::{build_probe_table, platform_web_engine_entries, web_engine_lines};
use omnilet_gallery::shell::Shell;

#[cfg(target_os = "macos")]
use common::gallery_hmi_dir;
#[cfg(target_os = "macos")]
use omnilet_gallery::mode_router::{
    CapturedFrame, ModeRouter, WebBackendPort, WebPresentation, WebProbe, WebEngineFactory,
};
#[cfg(target_os = "macos")]
use omnilet_gallery::native_view::NativeView;
#[cfg(target_os = "macos")]
use omnilet_gallery::shell::{AppMode, UiRect};
#[cfg(target_os = "macos")]
use omnilet_gallery::GalleryError;
#[cfg(target_os = "macos")]
use omnilet_hmi_host::host_input::HostInputEvent;
#[cfg(target_os = "macos")]
use std::cell::RefCell;
#[cfg(target_os = "macos")]
use std::collections::BTreeMap;
#[cfg(target_os = "macos")]
use std::path::{Path, PathBuf};
#[cfg(target_os = "macos")]
use std::rc::Rc;

#[cfg(target_os = "macos")]
#[derive(Default)]
struct EngineState {
    created: bool,
    load_calls: usize,
    active_calls: Vec<bool>,
    focus_calls: Vec<bool>,
    bounds: Vec<UiRect>,
    input_calls: usize,
}

#[cfg(target_os = "macos")]
struct FakeEngine {
    id: String,
    state: Rc<RefCell<EngineState>>,
}

#[cfg(target_os = "macos")]
impl FakeEngine {
    fn new(id: &str, state: Rc<RefCell<EngineState>>) -> Self {
        state.borrow_mut().created = true;
        Self {
            id: id.to_string(),
            state,
        }
    }
}

#[cfg(target_os = "macos")]
impl WebBackendPort for FakeEngine {
    fn load(&mut self, _web_dir: &Path) -> Result<(), GalleryError> {
        self.state.borrow_mut().load_calls += 1;
        Ok(())
    }
    fn pump(&mut self) -> Result<(), GalleryError> {
        Ok(())
    }
    fn frame_rgba(&self) -> Option<&[u8]> {
        None
    }
    fn set_active(&mut self, active: bool) -> Result<(), GalleryError> {
        self.state.borrow_mut().active_calls.push(active);
        Ok(())
    }
    fn handle_input(&mut self, _event: HostInputEvent) -> Result<(), GalleryError> {
        self.state.borrow_mut().input_calls += 1;
        Ok(())
    }
    fn served_hits(&self) -> usize {
        4
    }
    fn presentation(&self) -> WebPresentation {
        if self.id == "wkwebview" {
            WebPresentation::NativeView
        } else {
            WebPresentation::Frame
        }
    }
    fn set_body_bounds(&mut self, bounds: UiRect) -> Result<(), GalleryError> {
        self.state.borrow_mut().bounds.push(bounds);
        Ok(())
    }
    fn focus(&mut self, focused: bool) -> Result<(), GalleryError> {
        self.state.borrow_mut().focus_calls.push(focused);
        Ok(())
    }
    fn probe_state(&mut self) -> Result<WebProbe, GalleryError> {
        Ok(WebProbe {
            loaded: true,
            served: 4,
            bridge_ok: true,
            state: None,
        })
    }
    fn snapshot_rgba(&mut self) -> Result<CapturedFrame, GalleryError> {
        Ok(CapturedFrame {
            width: 1024,
            height: 712,
            rgba: vec![0; 1024 * 712 * 4],
        })
    }
}

#[cfg(target_os = "macos")]
type EngineStates = Rc<RefCell<BTreeMap<String, Rc<RefCell<EngineState>>>>>;

#[cfg(target_os = "macos")]
fn engine_states() -> EngineStates {
    Rc::new(RefCell::new(BTreeMap::new()))
}

#[cfg(target_os = "macos")]
fn state_for(states: &EngineStates, id: &str) -> Rc<RefCell<EngineState>> {
    states
        .borrow_mut()
        .entry(id.to_string())
        .or_default()
        .clone()
}

#[cfg(target_os = "macos")]
fn factory_for(states: &EngineStates) -> WebEngineFactory {
    let states = Rc::clone(states);
    Box::new(move |id: &str| {
        let state = state_for(&states, id);
        Ok(Box::new(FakeEngine::new(id, state)) as Box<dyn WebBackendPort>)
    })
}

fn shell_with(engines: Vec<omnilet_gallery::backend::WebEngineEntry>) -> Shell {
    let mut shell = Shell::new(build_probe_table(
        Ok("vulkan-test".into()),
        Err("no gl".into()),
    ));
    shell.set_web_engines(engines);
    shell
}

#[cfg(target_os = "macos")]
fn native() -> NativeView {
    NativeView::load(gallery_hmi_dir()).expect("native load")
}

#[test]
fn engine_default_is_wkwebview_on_macos_cef_on_linux() {
    let entries = platform_web_engine_entries(Ok(()));
    let shell = shell_with(entries.clone());
    if cfg!(target_os = "macos") {
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].id, "wkwebview");
        assert_eq!(entries[0].label, "WKWebView");
        assert_eq!(entries[1].id, "cef");
        assert_eq!(entries[1].label, "CEF OSR");
        assert_eq!(shell.active_engine_id(), Some("wkwebview"));
    } else {
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "cef");
        assert_eq!(entries[0].label, "CEF OSR");
        assert_eq!(shell.active_engine_id(), Some("cef"));
    }
    assert!(shell.active_engine_label() != "none");
}

#[cfg(target_os = "macos")]
#[test]
fn disabled_engine_click_keeps_previous_engine_and_status_reason() {
    let entries = platform_web_engine_entries(Err("CEF_BOOT_FAILED"));
    assert_eq!(entries[1].id, "cef");
    assert!(!entries[1].enabled);
    assert_eq!(entries[1].reason, "CEF_BOOT_FAILED");
    let states = engine_states();
    let factory = factory_for(&states);
    let mut router = ModeRouter::with_engine_factory(
        shell_with(entries),
        native(),
        factory,
        PathBuf::from("/fake/web"),
    );
    router.switch_mode(AppMode::Web).expect("web default engine loads");
    assert_eq!(router.shell().active_engine_id(), Some("wkwebview"));
    let selected = router.select_engine_entry(1).expect("disabled click handled");
    assert!(!selected);
    assert_eq!(router.shell().active_engine_id(), Some("wkwebview"));
    let status = router.shell().status().to_string();
    assert!(status.contains("CEF_BOOT_FAILED"), "{status}");
    assert!(!state_for(&states, "cef").borrow().created);
    assert!(!router.select_web_engine("cef").expect("direct disabled"));
    assert_eq!(router.shell().active_engine_id(), Some("wkwebview"));
}

#[cfg(target_os = "macos")]
#[test]
fn engine_state_retained_across_switch_no_sync() {
    let states = engine_states();
    let factory = factory_for(&states);
    let mut router = ModeRouter::with_engine_factory(
        shell_with(platform_web_engine_entries(Ok(()))),
        native(),
        factory,
        PathBuf::from("/fake/web"),
    );
    let wk = state_for(&states, "wkwebview");
    let cef = state_for(&states, "cef");
    router.switch_mode(AppMode::Web).expect("enter web");
    assert_eq!(router.shell().active_engine_id(), Some("wkwebview"));
    router
        .route_body_input(HostInputEvent::PointerTap { x: 10.0, y: 10.0 })
        .expect("wk tap");
    assert_eq!(wk.borrow().input_calls, 1);
    assert_eq!(cef.borrow().input_calls, 0);
    assert_eq!(wk.borrow().load_calls, 1);
    assert!(!cef.borrow().created);

    assert!(router.select_web_engine("cef").expect("switch cef"));
    assert_eq!(router.shell().active_engine_id(), Some("cef"));
    assert_eq!(cef.borrow().load_calls, 1);
    assert_eq!(cef.borrow().input_calls, 0, "cef starts with own state");
    router
        .route_body_input(HostInputEvent::PointerTap { x: 10.0, y: 10.0 })
        .expect("cef tap");
    assert_eq!(cef.borrow().input_calls, 1);
    assert_eq!(wk.borrow().input_calls, 1, "no sync to wk");

    assert!(router.select_web_engine("wkwebview").expect("back wk"));
    assert_eq!(wk.borrow().load_calls, 1, "wk stays alive hidden");
    assert_eq!(wk.borrow().input_calls, 1, "wk state retained");
    router
        .route_body_input(HostInputEvent::PointerTap { x: 10.0, y: 10.0 })
        .expect("wk tap 2");
    assert_eq!(wk.borrow().input_calls, 2);
    assert_eq!(cef.borrow().input_calls, 1);

    router.switch_mode(AppMode::Native).expect("native");
    router.switch_mode(AppMode::Web).expect("web again");
    assert_eq!(router.shell().active_engine_id(), Some("wkwebview"));
    assert_eq!(wk.borrow().load_calls, 1);
    assert_eq!(wk.borrow().input_calls, 2);
    assert_eq!(cef.borrow().input_calls, 1);
}

#[cfg(target_os = "macos")]
#[test]
fn engine_switch_releases_focus_and_input() {
    let states = engine_states();
    let factory = factory_for(&states);
    let mut router = ModeRouter::with_engine_factory(
        shell_with(platform_web_engine_entries(Ok(()))),
        native(),
        factory,
        PathBuf::from("/fake/web"),
    );
    let wk = state_for(&states, "wkwebview");
    let cef = state_for(&states, "cef");
    router.switch_mode(AppMode::Web).expect("enter web");
    assert_eq!(wk.borrow().active_calls, vec![true]);
    assert_eq!(wk.borrow().focus_calls, vec![true]);
    assert!(wk.borrow().active_calls.last() == Some(&true));
    router
        .route_body_input(HostInputEvent::Key {
            key: None,
            text: Some("a".into()),
            repeat: false,
        })
        .expect("wk input");
    assert_eq!(wk.borrow().input_calls, 1);
    assert_eq!(cef.borrow().input_calls, 0);

    assert!(router.select_web_engine("cef").expect("switch cef"));
    assert_eq!(wk.borrow().active_calls, vec![true, false]);
    assert_eq!(wk.borrow().focus_calls, vec![true, false]);
    assert_eq!(cef.borrow().active_calls, vec![true]);
    assert_eq!(cef.borrow().focus_calls, vec![true]);
    router
        .route_body_input(HostInputEvent::Key {
            key: None,
            text: Some("b".into()),
            repeat: false,
        })
        .expect("cef input");
    assert_eq!(wk.borrow().input_calls, 1, "input routed only to cef");
    assert_eq!(cef.borrow().input_calls, 1);

    router.switch_mode(AppMode::Native).expect("native");
    assert_eq!(cef.borrow().active_calls, vec![true, false]);
    assert_eq!(cef.borrow().focus_calls, vec![true, false]);
    let before = cef.borrow().input_calls;
    router
        .route_body_input(HostInputEvent::Key {
            key: None,
            text: Some("c".into()),
            repeat: false,
        })
        .expect("native input");
    assert_eq!(cef.borrow().input_calls, before, "no input after leaving web");
}

#[test]
fn web_probe_engine_entries_match_platform() {
    let ok = platform_web_engine_entries(Ok(()));
    if cfg!(target_os = "macos") {
        assert_eq!(ok.len(), 2);
        assert_eq!(ok[0].id, "wkwebview");
        assert!(ok[0].enabled && ok[0].is_default());
        assert_eq!(ok[1].id, "cef");
        assert!(ok[1].enabled && !ok[1].is_default());
        assert_eq!(
            web_engine_lines(&ok),
            vec![
                "WEB_ENGINE id=wkwebview label=WKWebView status=enabled default=1".to_string(),
                "WEB_ENGINE id=cef label=CEF OSR status=enabled default=0".to_string(),
            ]
        );
        let disabled = platform_web_engine_entries(Err("CEF_BOOT_FAILED"));
        assert!(!disabled[1].enabled);
        assert_eq!(disabled[1].reason, "CEF_BOOT_FAILED");
        assert_eq!(
            web_engine_lines(&disabled)[1],
            "WEB_ENGINE id=cef label=CEF OSR status=disabled default=0 reason=CEF_BOOT_FAILED"
        );
    } else {
        assert_eq!(ok.len(), 1);
        assert_eq!(ok[0].id, "cef");
        assert!(ok[0].enabled && ok[0].is_default());
        assert_eq!(
            web_engine_lines(&ok),
            vec!["WEB_ENGINE id=cef label=CEF OSR status=enabled default=1".to_string()]
        );
    }
}
