#[cfg(target_os = "macos")]
mod macos_tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use omnilet_hmi_host::clipboard::{
        ClipboardBackend, ClipboardError, HostClipboard, platform_clipboard_backend,
        platform_clipboard_backend_name,
    };
    use omnilet_hmi_host::macos_clipboard::{MacClipboardBackend, NO_TEXT_MESSAGE};

    fn unique_name(tag: &str) -> String {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        format!("dev.omnilet.test.pasteboard.{tag}.{}.{nanos}", std::process::id())
    }

    #[test]
    fn macos_clipboard_roundtrip_named_pasteboard() {
        let name = unique_name("roundtrip");
        let mut backend = MacClipboardBackend::with_pasteboard_name(&name);
        assert_eq!(backend.pasteboard_name(), Some(name.as_str()));
        backend.write_text("hello 世界").expect("write text");
        let read = backend.read_text().expect("read text");
        assert_eq!(read.as_deref(), Some("hello 世界"));
        backend.write_text("replaced").expect("replace text");
        assert_eq!(
            backend.read_text().expect("read replaced").as_deref(),
            Some("replaced")
        );
    }

    #[test]
    fn macos_clipboard_missing_text_fails_closed() {
        let name = unique_name("missing");
        let mut backend = MacClipboardBackend::with_pasteboard_name(&name);
        let error = backend.read_text().expect_err("empty pasteboard fails");
        match error {
            ClipboardError::Unavailable(message) => assert_eq!(message, NO_TEXT_MESSAGE),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn macos_clipboard_backend_selected_on_macos() {
        assert_eq!(platform_clipboard_backend_name(), "nspasteboard");
        let backend = platform_clipboard_backend();
        let clipboard = HostClipboard::with_backend(backend);
        assert!(format!("{clipboard:?}").contains("has_backend: true"));
    }
}
