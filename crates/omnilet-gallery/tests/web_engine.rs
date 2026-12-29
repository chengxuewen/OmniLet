use std::path::Path;

use omnilet_gallery::mode_router::{
    CapturedFrame, WebBackendPort, WebPresentation, WebProbe,
};
use omnilet_gallery::shell::UiRect;
use omnilet_gallery::web_view::WebView;
use omnilet_gallery::GalleryError;
use omnilet_hmi_host::host_input::HostInputEvent;

#[derive(Default)]
struct FrameEngine {
    bounds: Vec<UiRect>,
    focus: Vec<bool>,
    active: Vec<bool>,
    probe: WebProbe,
    snapshot: Option<CapturedFrame>,
}

impl WebBackendPort for FrameEngine {
    fn load(&mut self, _web_dir: &Path) -> Result<(), GalleryError> {
        Ok(())
    }
    fn pump(&mut self) -> Result<(), GalleryError> {
        Ok(())
    }
    fn frame_rgba(&self) -> Option<&[u8]> {
        None
    }
    fn set_active(&mut self, active: bool) -> Result<(), GalleryError> {
        self.active.push(active);
        Ok(())
    }
    fn handle_input(&mut self, _event: HostInputEvent) -> Result<(), GalleryError> {
        Ok(())
    }
    fn served_hits(&self) -> usize {
        self.probe.served
    }
    fn presentation(&self) -> WebPresentation {
        WebPresentation::Frame
    }
    fn set_body_bounds(&mut self, bounds: UiRect) -> Result<(), GalleryError> {
        self.bounds.push(bounds);
        Ok(())
    }
    fn focus(&mut self, focused: bool) -> Result<(), GalleryError> {
        self.focus.push(focused);
        Ok(())
    }
    fn probe_state(&mut self) -> Result<WebProbe, GalleryError> {
        Ok(self.probe.clone())
    }
    fn snapshot_rgba(&mut self) -> Result<CapturedFrame, GalleryError> {
        self.snapshot
            .clone()
            .ok_or_else(|| GalleryError::Web("snapshot missing".into()))
    }
}

#[derive(Default)]
struct NativeViewEngine {
    bounds: Vec<UiRect>,
    focus: Vec<bool>,
}

impl WebBackendPort for NativeViewEngine {
    fn load(&mut self, _web_dir: &Path) -> Result<(), GalleryError> {
        Ok(())
    }
    fn pump(&mut self) -> Result<(), GalleryError> {
        Ok(())
    }
    fn frame_rgba(&self) -> Option<&[u8]> {
        None
    }
    fn set_active(&mut self, _active: bool) -> Result<(), GalleryError> {
        Ok(())
    }
    fn handle_input(&mut self, _event: HostInputEvent) -> Result<(), GalleryError> {
        Ok(())
    }
    fn served_hits(&self) -> usize {
        4
    }
    fn presentation(&self) -> WebPresentation {
        WebPresentation::NativeView
    }
    fn set_body_bounds(&mut self, bounds: UiRect) -> Result<(), GalleryError> {
        self.bounds.push(bounds);
        Ok(())
    }
    fn focus(&mut self, focused: bool) -> Result<(), GalleryError> {
        self.focus.push(focused);
        Ok(())
    }
    fn probe_state(&mut self) -> Result<WebProbe, GalleryError> {
        Ok(WebProbe {
            loaded: true,
            served: 4,
            bridge_ok: true,
            state: Some("{\"count\":1}".into()),
        })
    }
    fn snapshot_rgba(&mut self) -> Result<CapturedFrame, GalleryError> {
        Ok(CapturedFrame {
            width: 2048,
            height: 1424,
            rgba: vec![0xAB; 2048 * 1424 * 4],
        })
    }
}

#[test]
fn web_backend_port_capability_and_body_rect() {
    let body = UiRect::new(0, 56, 1024, 712);
    let mut frame_engine = FrameEngine {
        probe: WebProbe {
            loaded: true,
            served: 7,
            bridge_ok: true,
            state: Some("ok".into()),
        },
        snapshot: Some(CapturedFrame {
            width: 1024,
            height: 712,
            rgba: vec![0x11; 1024 * 712 * 4],
        }),
        ..Default::default()
    };
    assert_eq!(frame_engine.presentation(), WebPresentation::Frame);
    frame_engine.set_body_bounds(body).expect("frame bounds");
    frame_engine.focus(true).expect("frame focus");
    frame_engine.focus(false).expect("frame blur");
    frame_engine.set_active(true).expect("frame active");
    assert_eq!(frame_engine.bounds, vec![body]);
    assert_eq!(frame_engine.focus, vec![true, false]);
    assert_eq!(frame_engine.active, vec![true]);
    assert_eq!(
        frame_engine.probe_state().expect("probe"),
        WebProbe {
            loaded: true,
            served: 7,
            bridge_ok: true,
            state: Some("ok".into())
        }
    );
    let snapshot = frame_engine.snapshot_rgba().expect("snapshot");
    assert_eq!((snapshot.width, snapshot.height), (1024, 712));
    assert_eq!(snapshot.rgba.len(), 1024 * 712 * 4);

    let mut native_engine = NativeViewEngine::default();
    assert_eq!(native_engine.presentation(), WebPresentation::NativeView);
    assert!(native_engine.frame_rgba().is_none());
    native_engine.set_body_bounds(body).expect("native bounds");
    native_engine.focus(true).expect("native focus");
    assert_eq!(native_engine.bounds, vec![body]);
    assert_eq!(native_engine.focus, vec![true]);
    let probe = native_engine.probe_state().expect("native probe");
    assert!(probe.loaded && probe.bridge_ok);
    assert_eq!(probe.served, 4);
    assert_eq!(probe.state.as_deref(), Some("{\"count\":1}"));
    let captured = native_engine.snapshot_rgba().expect("native snapshot");
    assert_eq!((captured.width, captured.height), (2048, 1424));
    assert_eq!(captured.rgba.len(), 2048 * 1424 * 4);
}

#[test]
fn cef_adapter_reports_frame_presentation_and_keeps_osr_behavior() {
    let mut web = WebView::new(None);
    assert_eq!(web.presentation(), WebPresentation::Frame);
    assert!(web.frame_rgba().is_none());
    assert_eq!(web.served_hits(), 0);
    let body = UiRect::new(0, 56, 1024, 712);
    assert!(matches!(
        web.set_body_bounds(body),
        Err(GalleryError::Web(_))
    ));
    assert!(matches!(web.focus(true), Err(GalleryError::Web(_))));

    let mut failed = WebView::new(Some("boot failed".into()));
    assert_eq!(failed.presentation(), WebPresentation::Frame);
    assert!(matches!(failed.set_body_bounds(body), Err(GalleryError::Web(_))));
    assert!(matches!(failed.focus(false), Err(GalleryError::Web(_))));
    assert!(matches!(failed.probe_state(), Err(GalleryError::Web(_))));
    assert!(matches!(failed.snapshot_rgba(), Err(GalleryError::Web(_))));
}

#[cfg(target_os = "macos")]
mod wkwebview_tests {
    use super::*;
    use omnilet_gallery::web_wkwebview::{
        BridgeState, SHIM_JS, body_bounds, clamp_body_bounds, payload_is_ok, probe_line,
        resolve_web_path, wkwebview_rect_for_body,
    };

    fn temp_web_dir(tag: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let root = std::env::temp_dir().join(format!(
            "omnilet-wkweb-test-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("web/pages/index")).expect("create web dir");
        std::fs::write(root.join("web/index.html"), "<html></html>").expect("index");
        std::fs::write(root.join("web/pages/index/index.css"), "body{}").expect("css");
        std::fs::write(root.join("secret.txt"), "secret").expect("secret");
        (root.join("web"), root)
    }

    #[test]
    fn wkwebview_protocol_rejects_traversal() {
        let (web_dir, root) = temp_web_dir("traversal");
        let ok = resolve_web_path(&web_dir, "omnilet://app/index.html").expect("index resolves");
        assert!(ok.ends_with("index.html"));
        let css = resolve_web_path(&web_dir, "omnilet://app/pages/index/index.css")
            .expect("relative css resolves");
        assert!(css.ends_with("pages/index/index.css"));
        assert!(resolve_web_path(&web_dir, "omnilet://app/../secret.txt").is_none());
        assert!(resolve_web_path(&web_dir, "omnilet://app/%2e%2e/secret.txt").is_none());
        assert!(resolve_web_path(&web_dir, "omnilet://app//etc/passwd").is_none());
        assert!(resolve_web_path(&web_dir, "omnilet://other/index.html").is_none());
        assert!(resolve_web_path(&web_dir, "omnilet://app/\0index.html").is_none());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn wkwebview_bridge_shim_maps_storage_get_set() {
        let mut state = BridgeState::default();
        let set = state
            .handle_ipc(r#"{"op":"storageSet","id":1,"key":"gallery-probe","value":"ok"}"#)
            .expect("set script");
        assert!(set.contains("window.omnilet.__dispatch(1, "));
        assert!(set.contains("\"ok\":true"));
        let get = state
            .handle_ipc(r#"{"op":"storageGet","id":2,"key":"gallery-probe"}"#)
            .expect("get script");
        assert!(get.contains("window.omnilet.__dispatch(2, "));
        assert!(get.contains("\"value\":\"ok\""));
        let missing = state
            .handle_ipc(r#"{"op":"storageGet","id":3,"key":"absent"}"#)
            .expect("missing script");
        assert!(missing.contains("\"value\":null"));
        let bad = state
            .handle_ipc(r#"{"op":"storageGet","id":4,"key":"../escape"}"#)
            .expect("bad key script");
        assert!(bad.contains("\"ok\":false"));
        assert!(bad.contains("invalid storage key"));
        assert!(
            state
                .handle_ipc(r#"{"op":"probeResult","payload":"\"ok\""}"#)
                .is_none()
        );
        assert_eq!(state.take_probe_payload().as_deref(), Some("\"ok\""));
        assert!(SHIM_JS.contains("window.cefQuery"));
        assert!(SHIM_JS.contains("window.omnilet.storage"));
        assert!(SHIM_JS.contains("window.ipc.postMessage"));
        assert!(SHIM_JS.contains("__dispatch"));
        assert!(payload_is_ok("\"ok\""));
        assert!(payload_is_ok("ok"));
        assert!(!payload_is_ok("\"bad\""));
    }

    #[test]
    fn wkwebview_body_clip_never_covers_topbar() {
        let body = body_bounds();
        assert_eq!(body, UiRect::new(0, 56, 1024, 712));
        assert!(body.y >= 56);
        assert_eq!(body.y + body.height as i32, 768);
        let clamped = clamp_body_bounds(UiRect::new(-10, 0, 2048, 900));
        assert_eq!(clamped.x, 0);
        assert_eq!(clamped.y, 56);
        assert!(clamped.y + clamped.height as i32 <= 768);
        let rect = wkwebview_rect_for_body(body);
        let (x, y): (f64, f64) = rect.position.to_logical::<f64>(2.0).into();
        let (width, height): (f64, f64) = rect.size.to_logical::<f64>(2.0).into();
        assert_eq!((x, y, width, height), (0.0, 56.0, 1024.0, 712.0));
    }

    #[test]
    fn wkwebview_probe_line_is_exact() {
        assert_eq!(
            probe_line(5, 1.0),
            "GALLERY_WEB_PROBE engine=wkwebview loaded=1 served=5 bridge=ok scale=1"
        );
        assert_eq!(
            probe_line(7, 2.0),
            "GALLERY_WEB_PROBE engine=wkwebview loaded=1 served=7 bridge=ok scale=2"
        );
    }
}
