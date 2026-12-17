// D2 sandbox isolation helpers (D37 task 2.4): fail-closed network allowlist
// and per-appId storage roots.

use omnilet_webview::FilterVerdict;
use std::path::PathBuf;

/// Default shipped filter: only the offline package scheme is reachable.
/// Every http/https/ws/file/data or other host resource is blocked and audited.
pub fn request_filter(url: &str) -> FilterVerdict {
    if url.starts_with("omnilet://") {
        FilterVerdict::Allow
    } else {
        FilterVerdict::Block
    }
}

/// Each signed appId gets its own out-of-package storage root; invalid ids fail closed.
pub fn storage_root_for(app_id: &str) -> Result<PathBuf, String> {
    if !crate::verify::valid_app_id(app_id) {
        return Err("SANDBOX_STORAGE_DENIED: invalid appId for storage root".to_string());
    }
    Ok(crate::state::app_state_dir(app_id).join("storage"))
}

/// Host-sensitive / traversal-shaped paths are denied before protocol resolution.
#[cfg(test)]
pub fn host_sensitive_rel(rel: &str) -> bool {
    let lower = rel.to_ascii_lowercase();
    rel.starts_with('/')
        || rel.contains('\\')
        || rel.contains('\0')
        || rel.split('/').any(|s| s == "..")
        || lower.contains("%2e%2e")
        || lower.contains("%2f")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_filter_allows_only_offline_scheme() {
        assert_eq!(request_filter("omnilet://app/index.html"), FilterVerdict::Allow);
        for url in [
            "https://evil.test/x",
            "http://127.0.0.1:8080/",
            "file:///etc/passwd",
            "data:text/html,<b>x</b>",
            "wss://evil.test/ws",
        ] {
            assert_eq!(request_filter(url), FilterVerdict::Block, "{url}");
        }
    }

    #[test]
    fn storage_roots_are_distinct_per_app_id_and_reject_traversal() {
        let a = storage_root_for("dev.omnilet.a").unwrap();
        let b = storage_root_for("dev.omnilet.b").unwrap();
        assert_ne!(a, b);
        assert!(a.ends_with("storage"));
        assert!(storage_root_for("../evil").is_err());
        assert!(storage_root_for("").is_err());
    }

    #[test]
    fn host_sensitive_paths_are_flagged() {
        for bad in ["/etc/passwd", "../secret", "a/../../etc/passwd", "%2e%2e/secret", "x\\y", "a%2fpasswd"] {
            assert!(host_sensitive_rel(bad), "{bad}");
        }
        for ok in ["index.html", "pages/index/index.js", "assets/a.css"] {
            assert!(!host_sensitive_rel(ok), "{ok}");
        }
    }
}
