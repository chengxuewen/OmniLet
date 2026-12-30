use super::*;

#[test]
fn mime_table() {
    assert_eq!(mime_for(std::path::Path::new("a/index.html")), "text/html");
    assert_eq!(mime_for(std::path::Path::new("x.wasm")), "application/wasm");
    assert_eq!(
        mime_for(std::path::Path::new("f.unknown")),
        "application/octet-stream"
    );
}

#[test]
fn omnilet_url_resolution_reuses_protocol_traversal_proofs() {
    let root = std::env::temp_dir().join(format!("omnilet-resolve-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("pages")).unwrap();
    std::fs::write(root.join("index.html"), b"<html><body>omnilet T6</body></html>").unwrap();
    std::fs::write(root.join("pages/app.js"), b"console.log(1)").unwrap();

    let st = ServingState::default();
    *st.root.lock().unwrap() = Some(root.clone());
    let provider = OfflineProvider { state: st.clone() };

    let (p, mime) = provider.resolve_omnilet("omnilet://app/index.html").expect("index");
    assert!(p.ends_with("index.html") && mime == "text/html");
    let (p, _) = provider.resolve_omnilet("omnilet://app/pages/app.js").expect("js");
    assert!(p.ends_with("pages/app.js"));
    let (p, _) = provider.resolve_omnilet("omnilet://app/").expect("root default");
    assert!(p.ends_with("index.html"));
    assert!(provider.resolve_omnilet("omnilet://app/index.html?x=1#y").is_some());
    assert!(provider.resolve_omnilet("omnilet://app/../../etc/passwd").is_none());
    assert!(provider.resolve_omnilet("https://example.com/x").is_none());
    assert_eq!(provider.served_hits(), 4, "each hit counted (example-side proof)");
    for name in ["NotoSansCJKsc-Regular.otf", "NotoSansCJKsc-Bold.otf"] {
        let url = format!("omnilet://app/omnilet-fonts/{name}");
        let (font, mime) = provider
            .resolve_virtual(&url)
            .expect("bundled font virtual asset");
        assert_eq!(mime, "font/otf");
        assert!(!font.is_empty());
    }
    assert_eq!(provider.served_hits(), 4, "virtual font is not counted as package hit");
    let _ = std::fs::remove_dir_all(&root);
}
