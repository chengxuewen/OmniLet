//! omnilet-container — the OmniLet host binary (standard mode).
//!
//! Skeleton gate for now: argument validation + honest version of the
//! dev-shell contract (docs/contracts/devtools-spec.md §1, D9-1: load-unpacked dir +
//! watch + CDP — window/WebView wiring lands with renderer.rs in this
//! crate's next task).
//!
//! Engine lane: D18/D16 — Linux standard mode is CefBackend (cef_engine),
//! no webkit2gtk dependency at all; wry belongs to the future winmac slice.

fn main() {
    std::process::exit(run(std::env::args().collect()));
}

mod supervisor;
mod update;
mod update_http;
mod watch;

use omnilet_container::{permission, sandbox, state, verify};
use omnilet_webview::{Bounds, WebViewBackend};
use permission::{NonInteractiveHost, PermissionDecision, PermissionGate};
use std::sync::{Arc, Mutex};

const DEFAULT_WINDOWED_DEBUG_PORT: u16 = 9222;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Cli {
    windowed: bool,
    dir: std::path::PathBuf,
    dev_unpacked: bool,
    watch: bool,
    debug_port: u16,
    update: Option<std::path::PathBuf>,
    update_url: Option<String>,
    dry_run: bool,
    status: bool,
    supervise: bool,
    disable_list: Option<std::path::PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CliError {
    name: &'static str,
    detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Preboot {
    windowed: bool,
    debug_port: u16,
}

fn valid_debug_port(port: u16) -> bool {
    port == 0 || port >= 1024
}

fn prescan(args: &[String]) -> Preboot {
    let windowed = args.iter().skip(1).any(|a| a == "--window");
    let default_port = if windowed { DEFAULT_WINDOWED_DEBUG_PORT } else { 0 };
    let mut debug_port = default_port;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--debug-port"
            && let Some(v) = args.get(i + 1)
            && let Ok(p) = v.parse::<u16>()
            && valid_debug_port(p)
        {
            debug_port = p;
        }
        i += 1;
    }
    Preboot { windowed, debug_port }
}

fn parse_args(args: &[String]) -> Result<Cli, CliError> {
    let mut windowed = false;
    let mut dev_unpacked = false;
    let mut watch = false;
    let mut dir: Option<std::path::PathBuf> = None;
    let mut debug_port: Option<u16> = None;
    let mut update = None;
    let mut update_url = None;
    let mut dry_run = false;
    let mut status = false;
    let mut supervise = false;
    let mut disable_list = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dir" => {
                let Some(v) = args.get(i + 1) else {
                    return Err(CliError { name: "INVALID_ARGS", detail: "--dir expects a path".into() });
                };
                if dir.is_some() {
                    return Err(CliError { name: "INVALID_ARGS", detail: "--dir given twice".into() });
                }
                dir = Some(std::path::PathBuf::from(v));
                i += 1;
            }
            "--update" => {
                let Some(v) = args.get(i + 1) else {
                    return Err(CliError { name: "INVALID_ARGS", detail: "--update expects a candidate directory".into() });
                };
                update = Some(std::path::PathBuf::from(v));
                i += 1;
            }
            "--update-url" => {
                let Some(v) = args.get(i + 1) else {
                    return Err(CliError { name: "INVALID_ARGS", detail: "--update-url expects a base URL".into() });
                };
                if update_url.is_some() {
                    return Err(CliError { name: "INVALID_ARGS", detail: "--update-url given twice".into() });
                }
                update_url = Some(v.clone());
                i += 1;
            }
            "--disable-list" => {
                let Some(v) = args.get(i + 1) else {
                    return Err(CliError { name: "INVALID_ARGS", detail: "--disable-list expects a signed JSON path".into() });
                };
                disable_list = Some(std::path::PathBuf::from(v));
                i += 1;
            }
            "--dry-run" => dry_run = true,
            "--status" => status = true,
            "--supervise" => supervise = true,
            "--window" => windowed = true,
            "--dev-unpacked" => dev_unpacked = true,
            "--watch" => watch = true,
            "--debug-port" => {
                let Some(v) = args.get(i + 1) else {
                    return Err(CliError { name: "INVALID_DEBUG_PORT", detail: "--debug-port expects a value".into() });
                };
                let Ok(p) = v.parse::<u16>() else {
                    return Err(CliError { name: "INVALID_DEBUG_PORT", detail: format!("bad port {v:?}") });
                };
                if !valid_debug_port(p) {
                    return Err(CliError {
                        name: "INVALID_DEBUG_PORT",
                        detail: format!("{p} must be 0 (disabled) or 1024-65535 (loopback)"),
                    });
                }
                debug_port = Some(p);
                i += 1;
            }
            other => {
                return Err(CliError { name: "INVALID_ARGS", detail: format!("unknown arg {other:?} (try --help)") });
            }
        }
        i += 1;
    }
    if watch && !windowed {
        return Err(CliError { name: "WATCH_REQUIRES_WINDOW", detail: "--watch requires --window".into() });
    }
    if update.is_some() && update_url.is_some() {
        return Err(CliError { name: "INVALID_ARGS", detail: "--update and --update-url are mutually exclusive".into() });
    }
    if dry_run && update.is_none() && update_url.is_none() {
        return Err(CliError { name: "INVALID_ARGS", detail: "--dry-run requires --update or --update-url".into() });
    }
    let modes = [update.is_some(), update_url.is_some(), status, supervise];
    if modes.iter().filter(|m| **m).count() > 1 {
        return Err(CliError {
            name: "INVALID_ARGS",
            detail: "--update, --update-url, --status and --supervise are mutually exclusive".into(),
        });
    }
    let Some(dir) = dir else {
        return Err(CliError { name: "INVALID_ARGS", detail: "no mode given (try --help; --dir <path> is required)".into() });
    };
    let debug_port = debug_port.unwrap_or(if windowed { DEFAULT_WINDOWED_DEBUG_PORT } else { 0 });
    Ok(Cli { windowed, dir, dev_unpacked, watch, debug_port, update, update_url, dry_run, status, supervise, disable_list })
}

fn help_text() -> &'static str {
    "omnilet-container [options]\n\
     \x20 --dir <path>       load a signed mini-app package directory (default: headless proof lane)\n\
     \x20 --window           open the CEF native window host (with --dir)\n\
     \x20 --dev-unpacked     dev-only: load an unpacked directory without signature verification\n\
     \x20 --watch            windowed dev shell: bounded (<=512 files) 300ms debounced hot reload\n\
     \x20 --debug-port <p>   loopback CDP port for --window (default 9222; 0 disables)\n\
     \x20 --update <path>    update the --dir slot from a signed candidate package\n\
     \x20 --update-url <u>   update the --dir slot by downloading a signed package over HTTP\n\
     \x20 --dry-run          with --update/--update-url: report planned changes, mutate nothing\n\
     \x20 --status           print per-app state JSON for the --dir slot\n\
     \x20 --supervise        launch through the supervisor (3-strike crash rollback)\n\
     \x20 --disable-list <p> signed version-disable list to refuse disabled versions\n\
     \x20 --help             this message"
}

fn run(args: Vec<String>) -> i32 {
    // CEF-01 ordering (live-caught): engine boot (execute_process) runs BEFORE
    // full CLI parsing — CEF relaunches this binary with --type=zygote/utility
    // children that must not be judged by the flag parser below. The pre-scan
    // only selects the boot mode/port; no argument is rejected before boot.
    let pre = prescan(&args);
    #[cfg(debug_assertions)]
    let injected_boot_failure = std::env::var_os("OMNILET_TEST_ENGINE_BOOT_FAIL").is_some();
    #[cfg(not(debug_assertions))]
    let injected_boot_failure = false;
    let management = args
        .iter()
        .skip(1)
        .any(|a| matches!(a.as_str(), "--update" | "--update-url" | "--status" | "--supervise"));
    let boot_result = if injected_boot_failure {
        Err(omnilet_webview::WebviewError::Lifecycle("injected boot failure (OMNILET_TEST_ENGINE_BOOT_FAIL)".into()))
    } else if management {
        Ok(())
    } else {
        omnilet_cef::CefBackend::boot_with(omnilet_cef::BootOptions {
            windowed: pre.windowed,
            debug_port: pre.debug_port,
            ..Default::default()
        })
    };
    if let Err(e) = boot_result {
        eprintln!("error: ENGINE_BOOT_FAILED: {e}");
        return 1;
    }
    if matches!(args.get(1).map(String::as_str), Some("--help" | "-h")) {
        println!("{}", help_text());
        return 0;
    }
    let cli = match parse_args(&args[1..]) {
        Ok(cli) => cli,
        Err(err) => {
            eprintln!("error: {}: {}", err.name, err.detail);
            return 1;
        }
    };
    dispatch(cli, &args)
}

fn dispatch(cli: Cli, raw_args: &[String]) -> i32 {
    if let Some(candidate) = &cli.update {
        let injection = update_fail_injection();
        return match update::run_update(
            &cli.dir,
            candidate,
            cli.dry_run,
            cli.disable_list.as_deref(),
            injection.as_deref(),
        ) {
            Ok(json) => {
                println!("{json}");
                0
            }
            Err(e) => {
                eprintln!("error: {e}");
                1
            }
        };
    }
    if let Some(url) = &cli.update_url {
        let injection = update_fail_injection();
        return match update_http::run_update_url(
            &cli.dir,
            url,
            cli.dry_run,
            cli.disable_list.as_deref(),
            injection.as_deref(),
        ) {
            Ok(json) => {
                println!("{json}");
                0
            }
            Err(e) => {
                eprintln!("error: {e}");
                1
            }
        };
    }
    if cli.status {
        return match update::status_json(&cli.dir) {
            Ok(json) => {
                println!("{json}");
                0
            }
            Err(e) => {
                eprintln!("error: {e}");
                1
            }
        };
    }
    if cli.supervise {
        return supervisor::run_supervised(&cli.dir, raw_args);
    }
    match std::fs::metadata(&cli.dir) {
        Ok(m) if m.is_dir() => {}
        _ => {
            eprintln!("error: --dir expects an existing directory");
            return 1;
        }
    }
    // D30 + D37 card 1: authenticate before anything loads — detached signature over the
    // exact manifest bytes, then appId, per-file sha256/size, and signed capability sidecar.
    let (app_id, capabilities, version) = if cli.dev_unpacked {
        (state::sanitize_dev_app_id(&cli.dir), verify::read_capabilities(&cli.dir), None)
    } else {
        match verify::verify_package(&cli.dir) {
            Ok(v) => (v.app_id, v.capabilities, Some(v.version)),
            Err(why) => {
                eprintln!("error: {why}");
                return 1;
            }
        }
    };
    if let (Some(list), Some(ver)) = (&cli.disable_list, &version)
        && let Err(e) = update::check_disabled(&app_id, ver, list)
    {
        eprintln!("error: {e}");
        return 1;
    }
    omnilet_cef::set_app_identity(&app_id);
    let app_dir = state::app_state_dir(&app_id);
    let storage_root = match sandbox::storage_root_for(&app_id) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    let gate = Arc::new(Mutex::new(PermissionGate::new(
        &app_id,
        capabilities,
        app_dir,
        Box::new(NonInteractiveHost { forced: test_permission_override() }),
    )));
    let guard_gate = gate.clone();
    omnilet_cef::set_dispatch_guard(Arc::new(move |method| {
        guard_gate
            .lock()
            .map_err(|_| "CAPABILITY_DENIED: permission state poisoned".to_string())?
            .authorize(method)
    }));
    if crash_before_ready_injected() {
        eprintln!("error: TEST_CRASH_BEFORE_READY: injected pre-ready crash");
        return 1;
    }
    if cli.windowed {
        load_windowed(&cli, &storage_root)
    } else {
        load_headless(&cli.dir, &storage_root)
    }
}

fn update_fail_injection() -> Option<String> {
    #[cfg(debug_assertions)]
    {
        std::env::var("OMNILET_TEST_UPDATE_FAIL").ok().filter(|s| !s.is_empty())
    }
    #[cfg(not(debug_assertions))]
    {
        None
    }
}

fn crash_before_ready_injected() -> bool {
    #[cfg(debug_assertions)]
    {
        std::env::var_os("OMNILET_TEST_CRASH_BEFORE_READY").is_some()
    }
    #[cfg(not(debug_assertions))]
    {
        false
    }
}

fn write_ready_marker() {
    if let Some(path) = std::env::var_os("OMNILET_READY_MARKER") {
        let p = std::path::PathBuf::from(path);
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(p, b"ready\n");
    }
}

fn test_permission_override() -> Option<PermissionDecision> {
    #[cfg(debug_assertions)]
    {
        match std::env::var("OMNILET_TEST_PERMISSION_DECISION").ok().as_deref() {
            Some("allow") => return Some(PermissionDecision::Allow),
            Some("deny") => return Some(PermissionDecision::Deny),
            _ => {}
        }
    }
    None
}

fn load_windowed(cli: &Cli, data_root: &std::path::Path) -> i32 {
    omnilet_cef::register_storage_handlers(data_root);
    let mut backend = omnilet_cef::CefBackend::default();
    backend.set_request_filter(Arc::new(|url: &str| sandbox::request_filter(url)));
    backend.set_navigation_policy(omnilet_webview::NavigationPolicy::default());
    let parent = omnilet_webview::WebviewParent(std::sync::Arc::new(0u8));
    if let Err(e) = backend.create(parent, Bounds { x: 0, y: 0, width: 800, height: 600 }) {
        eprintln!("error: WINDOW_CREATE_FAILED: {e}");
        return 1;
    }
    if let Err(e) = backend.load_offline_dir(&cli.dir) {
        eprintln!("error: WINDOW_LOAD_FAILED: {e}");
        backend.destroy().ok();
        return 1;
    }
    let mut watcher = if cli.watch {
        match watch::snapshot(&cli.dir) {
            Ok(sig) => Some(watch::ChangeDebounce::new(sig)),
            Err(e) => {
                eprintln!("warn: WATCH_BOUNDED: {e}");
                None
            }
        }
    } else {
        None
    };
    write_ready_marker();
    println!("WINDOW-READY dir={:?} debug_port={}", cli.dir, cli.debug_port);
    let mut last_scan = std::time::Instant::now();
    loop {
        backend.pump_drive();
        std::thread::sleep(std::time::Duration::from_millis(16));
        if backend.is_closed() {
            break;
        }
        if let Some(deb) = watcher.as_mut()
            && last_scan.elapsed() >= std::time::Duration::from_millis(100)
        {
            last_scan = std::time::Instant::now();
            match watch::snapshot(&cli.dir) {
                Ok(sig) => {
                    if deb.observe(sig, std::time::Instant::now(), watch::WATCH_DEBOUNCE) {
                        if !cli.dev_unpacked
                            && let Err(why) = verify::verify_package(&cli.dir)
                        {
                            eprintln!("error: {why}");
                            backend.destroy().ok();
                            return 1;
                        }
                        if let Err(e) = backend.load_offline_dir(&cli.dir) {
                            eprintln!("error: WINDOW_LOAD_FAILED: {e}");
                            backend.destroy().ok();
                            return 1;
                        }
                        eprintln!("WINDOW-RELOADED");
                    }
                }
                Err(e) => {
                    eprintln!("warn: WATCH_BOUNDED: {e}");
                    watcher = None;
                }
            }
        }
    }
    backend.destroy().ok();
    println!("WINDOW-CLOSED");
    0
}

/// Headless load-and-prove lane (B0 full window form lands with the CEF-07
/// bridge/texture work — this is its CI-usable predecessor): boot, create
/// OSR backend, load the offline dir, pump to proof, report.
///
/// Task 8 proof ring — THREE legs (D22 Card 4 two-leg + the serving leg):
///   1. painted && offline_served > 0 (the T9 lane, unchanged)
///   2. pixel leg: center_pixel() ever non-black (frame really composited)
///   3. DOM-state echo probe: the CONTAINER drives its own proof — once legs
///      1 land it evals `omnilet.storage.set('probe', <#app span text>)` over
///      the live D20 eval lane; the native storage handler (Task 8) writes
///      store.json and this loop polls for it. Bridge + DOM + storage close
///      the loop without any proof code in the author package.
fn load_headless(dir: &std::path::Path, data_root: &std::path::Path) -> i32 {
    // native store root is outside the package tree (invariant-6) and keyed by signed appId.
    omnilet_cef::register_storage_handlers(data_root);
    let store = data_root.join("store.json");
    let mut backend = omnilet_cef::CefBackend::default();
    backend.set_request_filter(Arc::new(|url: &str| sandbox::request_filter(url)));
    backend.set_navigation_policy(omnilet_webview::NavigationPolicy::default());
    let parent = omnilet_webview::WebviewParent(std::sync::Arc::new(0u8));
    if backend
        .create(parent, Bounds { x: 0, y: 0, width: 1024, height: 768 })
        .is_err()
    {
        eprintln!("error: backend create failed");
        return 1;
    }
    if backend.load_offline_dir(dir).is_err() {
        eprintln!("error: offline load failed");
        backend.destroy().ok();
        return 1;
    }
    let start = std::time::Instant::now();
    let mut pixel_ok = false;
    let mut probe_ok = false;
    let mut last_eval = start;
    let ok = loop {
        backend.pump_drive();
        std::thread::sleep(std::time::Duration::from_millis(5));
        if backend.painted() && backend.offline_served() > 0 {
            // DOM-state echo probe (D22 Card 4): fire-and-forget eval (the
            // result channel is T7+); the verdict observes the STORE, not eval.
            // RETRY every 300ms: the first paint can beat page-JS execution, so
            // the early probes legitimately read an empty region — each set is
            // idempotent, and the store converges to "0" once the runtime mounts.
            if last_eval.elapsed() > std::time::Duration::from_millis(300) {
                last_eval = std::time::Instant::now();
                let _ = backend.eval(
                    "window.omnilet && window.omnilet.storage && window.omnilet.storage.set('probe', (document.querySelector('#app span') || {}).textContent || '')",
                );
            }
            if let Some(px) = backend.center_pixel()
                && px != (0, 0, 0)
            {
                pixel_ok = true;
            }
        }
        if let Ok(raw) = std::fs::read_to_string(&store)
            && raw.contains("\"probe\"")
            && raw.contains("\"0\"")
        {
            probe_ok = true;
        }
        if backend.painted() && backend.offline_served() > 0 && pixel_ok && probe_ok {
            break true;
        }
        if start.elapsed() > std::time::Duration::from_secs(15) {
            break false;
        }
    };
    backend.destroy().ok();
    if ok {
        write_ready_marker();
        println!("LOADED {dir:?} painted served={} probe=OK", backend.offline_served());
        0
    } else {
        eprintln!(
            "error: proof incomplete painted={} served={} pixel={pixel_ok} probe={probe_ok}",
            backend.painted(),
            backend.offline_served()
        );
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(a: &str, b: Option<&str>) -> Vec<String> {
        let mut v = vec!["omnilet-container".to_string(), a.to_string()];
        if let Some(x) = b {
            v.push(x.to_string());
        }
        v
    }

    #[test]
    fn help_exits_zero() {
        assert_eq!(run(argv("--help", None)), 0);
    }

    #[test]
    fn missing_dir_and_unknown_args_fail() {
        assert_eq!(run(argv("--dir", Some("/nonexistent-omnilet-test-dir"))), 1);
        assert_eq!(run(argv("--wat", None)), 1);
        assert_eq!(run(vec!["omnilet-container".to_string()]), 1);
    }

    #[test]
    fn existing_dir_without_manifest_fails_closed() {
        let dir = std::env::temp_dir().join(format!("omnilet-cli-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // dir exists, no manifest.json -> D8-1 fail-closed path, rc 1
        assert_eq!(run(argv("--dir", Some(dir.to_str().unwrap()))), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
    fn flags(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parse_default_headless_dir_has_no_debug_port() {
        let cli = parse_args(&flags(&["--dir", "/tmp/pkg"])).unwrap();
        assert!(!cli.windowed);
        assert_eq!(cli.dir, std::path::PathBuf::from("/tmp/pkg"));
        assert!(!cli.dev_unpacked);
        assert!(!cli.watch);
        assert_eq!(cli.debug_port, 0);
    }

    #[test]
    fn parse_windowed_defaults_debug_port_loopback_value() {
        let cli = parse_args(&flags(&["--window", "--dir", "/tmp/pkg"])).unwrap();
        assert!(cli.windowed);
        assert_eq!(cli.debug_port, DEFAULT_WINDOWED_DEBUG_PORT);
    }

    #[test]
    fn parse_windowed_dev_watch_and_explicit_port() {
        let cli = parse_args(&flags(&["--dir", "pkg", "--window", "--dev-unpacked", "--watch", "--debug-port", "9333"])).unwrap();
        assert!(cli.windowed && cli.dev_unpacked && cli.watch);
        assert_eq!(cli.dir, std::path::PathBuf::from("pkg"));
        assert_eq!(cli.debug_port, 9333);
    }

    #[test]
    fn parse_debug_port_zero_disables_and_bad_port_is_named_error() {
        let cli = parse_args(&flags(&["--window", "--dir", "pkg", "--debug-port", "0"])).unwrap();
        assert_eq!(cli.debug_port, 0);
        for bad in ["80", "65536", "abc"] {
            let err = parse_args(&flags(&["--window", "--dir", "pkg", "--debug-port", bad])).unwrap_err();
            assert_eq!(err.name, "INVALID_DEBUG_PORT");
        }
    }

    #[test]
    fn parse_watch_requires_window_and_unknown_or_missing_dir_is_invalid_args() {
        assert_eq!(parse_args(&flags(&["--dir", "pkg", "--watch"])).unwrap_err().name, "WATCH_REQUIRES_WINDOW");
        assert_eq!(parse_args(&flags(&["--window", "--wat"])).unwrap_err().name, "INVALID_ARGS");
        assert_eq!(parse_args(&flags(&["--window"])).unwrap_err().name, "INVALID_ARGS");
    }

    #[test]
    fn parse_update_status_supervise_flags_and_mode_conflicts() {
        let cli = parse_args(&flags(&["--dir", "slot", "--update", "cand", "--dry-run", "--disable-list", "list.json"])).unwrap();
        assert_eq!(cli.update, Some(std::path::PathBuf::from("cand")));
        assert!(cli.dry_run);
        assert_eq!(cli.disable_list, Some(std::path::PathBuf::from("list.json")));
        let st = parse_args(&flags(&["--dir", "slot", "--status"])).unwrap();
        assert!(st.status);
        let sup = parse_args(&flags(&["--window", "--dir", "slot", "--supervise"])).unwrap();
        assert!(sup.supervise && sup.windowed);
        assert_eq!(parse_args(&flags(&["--dir", "slot", "--dry-run"])).unwrap_err().name, "INVALID_ARGS");
        assert_eq!(
            parse_args(&flags(&["--dir", "slot", "--status", "--supervise"])).unwrap_err().name,
            "INVALID_ARGS"
        );
        let net = parse_args(&flags(&["--dir", "slot", "--update-url", "http://127.0.0.1:1/pkg", "--dry-run"])).unwrap();
        assert_eq!(net.update_url.as_deref(), Some("http://127.0.0.1:1/pkg"));
        assert!(net.dry_run);
        assert_eq!(
            parse_args(&flags(&["--dir", "slot", "--update", "cand", "--update-url", "http://x"])).unwrap_err().name,
            "INVALID_ARGS"
        );
        assert_eq!(
            parse_args(&flags(&["--dir", "slot", "--update-url"])).unwrap_err().name,
            "INVALID_ARGS"
        );
    }

    #[test]
    fn prescan_picks_windowed_mode_and_port_before_cli_parsing() {
        assert_eq!(prescan(&flags(&["bin", "--dir", "pkg"])), Preboot { windowed: false, debug_port: 0 });
        assert_eq!(prescan(&flags(&["bin", "--window", "--dir", "pkg"])), Preboot { windowed: true, debug_port: DEFAULT_WINDOWED_DEBUG_PORT });
        assert_eq!(prescan(&flags(&["bin", "--window", "--dir", "pkg", "--debug-port", "9444"])), Preboot { windowed: true, debug_port: 9444 });
        assert_eq!(prescan(&flags(&["bin", "--window", "--dir", "pkg", "--debug-port", "0"])), Preboot { windowed: true, debug_port: 0 });
    }

}
