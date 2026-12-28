use omnilet_webview::WebviewError;

/// Map the CEF initialize return code to a WebviewError instead of panicking.
pub fn map_initialize_result(ok: i32) -> Result<(), WebviewError> {
    if ok == 1 {
        Ok(())
    } else {
        Err(WebviewError::Lifecycle(format!(
            "cef initialize failed (returned {ok})"
        )))
    }
}

/// Debug-only boot failure injection shared with the container test hook.
pub fn injected_boot_failure() -> bool {
    std::env::var_os("OMNILET_TEST_ENGINE_BOOT_FAIL").is_some()
}
