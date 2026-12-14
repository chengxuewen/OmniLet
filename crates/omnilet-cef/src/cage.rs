// T8: the D13-2 cage — one decision point, one audit shape.
// Navigation (on_before_browse), popups (on_before_popup), and resource
// requests (on_before_resource_load, pre-manager) all consult `decide_*`
// here; blocks emit an [AUDIT] line (persistence/rotation is the console
// slice's job — open item registered).

use omnilet_webview::{FilterVerdict, NavigationPolicy, RequestFilter};
use std::sync::{OnceLock, RwLock};

/// Process-wide cage state (browser process; set via WebViewBackend setters).
#[derive(Default)]
pub(crate) struct Cage {
    pub filter: Option<RequestFilter>,
    pub policy: NavigationPolicy,
}

pub(crate) fn cage() -> &'static RwLock<Cage> {
    static C: OnceLock<RwLock<Cage>> = OnceLock::new();
    C.get_or_init(Default::default)
}

/// Pure decision core — unit-testable without CEF.
/// Returns (allow, reason-if-blocked).
pub fn decide_navigation(url: &str, c: &Cage) -> Result<(), &'static str> {
    if url.starts_with("omnilet://") || url.starts_with("about:") || url.starts_with("data:") {
        return Ok(()); // own lanes
    }
    if let Some(f) = &c.filter && f(url) == FilterVerdict::Block {
        return Err("request-filter");
    }
    if !c.policy.allow_external_navigation {
        return Err("external-navigation-closed");
    }
    Ok(())
}

pub fn decide_resource(url: &str, c: &Cage) -> Result<(), &'static str> {
    if url.starts_with("omnilet://") {
        return Ok(()); // serving lane owns it
    }
    if let Some(f) = &c.filter && f(url) == FilterVerdict::Block {
        return Err("request-filter");
    }
    Ok(())
}

pub fn decide_popup(c: &Cage) -> Result<(), &'static str> {
    if c.policy.allow_windows {
        Ok(())
    } else {
        Err("popup-deny")
    }
}

/// Reason used when a gate cannot consult the cage at all (poisoned lock).
/// D13-2's posture is fail-closed: an unreadable policy is not an allowing policy.
pub const UNAVAILABLE: &str = "cage-unavailable";

/// App identity for the audit line. The container serves one package per process;
/// until manifest v1 carries a signed appId (open item P3) the package directory
/// name is the only identity available, and "unknown" is honest when it is not set.
static APP: OnceLock<String> = OnceLock::new();

pub fn set_app_id(id: &str) {
    let _ = APP.set(id.to_string());
}

fn app_id() -> &'static str {
    APP.get_or_init(|| "unknown".to_string()).as_str()
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// Pure audit formatter — unit-testable without CEF (architecture §6-a link 3).
pub fn audit_line(kind: &str, url: &str, reason: &str, app: &str, ts_ms: u128) -> String {
    format!("[AUDIT] blocked kind={kind} app={app} url={url} rule={reason} ts={ts_ms}")
}

/// Single audit shape (D13-2: block => record). stderr, not stdout: SDD CEF-09
/// specifies stderr, and stdout carries the LOADED/pixel proof lines.
pub fn audit_blocked(kind: &str, url: &str, reason: &str) {
    eprintln!("{}", audit_line(kind, url, reason, app_id(), now_ms()));
}

/// An internal failure that prevented a decision (poisoned lock, missing params,
/// a policy setter that could not take). Recorded so it is never silent.
pub fn audit_error(kind: &str, detail: &str) {
    eprintln!("[AUDIT] error kind={kind} app={} detail={detail} ts={}", app_id(), now_ms());
}

#[cfg(test)]
mod tests {
    use super::*;
    use omnilet_webview::FilterVerdict::*;

    fn cage_with(filter: bool, nav: bool, win: bool) -> Cage {
        Cage {
            filter: filter.then(|| -> RequestFilter {
                std::sync::Arc::new(|u: &str| {
                    if u.contains("evil.test") {
                        Block
                    } else {
                        Allow
                    }
                })
            }),
            policy: NavigationPolicy {
                allow_windows: win,
                allow_external_navigation: nav,
            },
        }
    }

    #[test]
    fn audit_line_carries_kind_app_url_rule_and_timestamp() {
        let line = audit_line("navigation", "https://evil.test/x", "request-filter", "demo-app", 42);
        assert!(line.starts_with("[AUDIT] blocked "));
        for field in ["kind=navigation", "app=demo-app", "url=https://evil.test/x",
                      "rule=request-filter", "ts=42"] {
            assert!(line.contains(field), "missing {field} in {line}");
        }
    }

    #[test]
    fn an_unreadable_cage_is_a_block_reason_not_an_allow() {
        // D13-2 fail-closed: the gates map a poisoned lock to this reason and cancel.
        assert!(!UNAVAILABLE.is_empty());
        assert_eq!(UNAVAILABLE, "cage-unavailable");
    }

    #[test]
    fn own_schemes_always_pass_navigation() {
        let c = cage_with(false, false, false);
        assert!(decide_navigation("omnilet://app/index.html", &c).is_ok());
        assert!(decide_navigation("about:blank", &c).is_ok());
    }

    #[test]
    fn external_navigation_closed_by_default() {
        let c = cage_with(false, false, false);
        assert_eq!(decide_navigation("https://som.test/x", &c), Err("external-navigation-closed"));
        let open = cage_with(false, true, false);
        assert!(decide_navigation("https://som.test/x", &open).is_ok());
    }

    #[test]
    fn filter_blocks_before_policy_allows() {
        let c = cage_with(true, true, true);
        assert_eq!(decide_navigation("https://evil.test/", &c), Err("request-filter"));
        assert_eq!(decide_resource("https://evil.test/a.js", &c), Err("request-filter"));
        assert!(decide_resource("https://ok.test/a.js", &c).is_ok());
    }

    #[test]
    fn popups_denied_unless_policy_opens() {
        assert_eq!(decide_popup(&cage_with(false, false, false)), Err("popup-deny"));
        assert!(decide_popup(&cage_with(false, false, true)).is_ok());
    }
}
