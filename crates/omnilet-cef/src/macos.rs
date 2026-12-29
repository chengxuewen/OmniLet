//! macOS CEF helper entry and app-bundle layout checks.

use std::path::Path;

pub const MACOS_APP_NAME: &str = "OmniLet Gallery";
pub const MACOS_FRAMEWORK: &str = "Chromium Embedded Framework.framework";
pub const MACOS_HELPERS: [&str; 5] = [
    "OmniLet Gallery Helper",
    "OmniLet Gallery Helper (GPU)",
    "OmniLet Gallery Helper (Renderer)",
    "OmniLet Gallery Helper (Plugin)",
    "OmniLet Gallery Helper (Alerts)",
];

/// Verify the official macOS app-bundle layout required by CEF.
pub fn validate_macos_bundle_layout(app_root: &Path) -> Result<(), String> {
    let contents = app_root.join("Contents");
    let executable = contents.join("MacOS").join(MACOS_APP_NAME);
    if !executable.is_file() {
        return Err(format!("missing main executable: {}", executable.display()));
    }
    let framework = contents
        .join("Frameworks")
        .join(MACOS_FRAMEWORK)
        .join("Chromium Embedded Framework");
    if !framework.is_file() {
        return Err(format!("missing CEF framework: {}", framework.display()));
    }
    for helper in MACOS_HELPERS {
        let app = contents.join("Frameworks").join(format!("{helper}.app"));
        let exe = app.join("Contents").join("MacOS").join(helper);
        let plist = app.join("Contents").join("Info.plist");
        if !exe.is_file() {
            return Err(format!("missing helper executable: {}", exe.display()));
        }
        if !plist.is_file() {
            return Err(format!("missing helper Info.plist: {}", plist.display()));
        }
    }
    Ok(())
}

/// Debug-only deterministic boot failure hook for acceptance tests.
pub fn injected_cef_boot_failure() -> bool {
    #[cfg(debug_assertions)]
    {
        std::env::var_os("OMNILET_TEST_CEF_BOOT_FAIL").is_some()
    }
    #[cfg(not(debug_assertions))]
    {
        false
    }
}

/// Resolve and validate the `.app` bundle root of the running executable.
#[cfg(target_os = "macos")]
pub fn current_macos_bundle_root() -> Result<std::path::PathBuf, String> {
    let exe = std::env::current_exe().map_err(|error| format!("current exe: {error}"))?;
    let macos_dir = exe
        .parent()
        .ok_or_else(|| format!("current exe has no parent: {}", exe.display()))?;
    if macos_dir.file_name().and_then(|name| name.to_str()) != Some("MacOS") {
        return Err(format!("not inside an app bundle: {}", exe.display()));
    }
    let contents = macos_dir
        .parent()
        .ok_or_else(|| format!("missing Contents: {}", exe.display()))?;
    if contents.file_name().and_then(|name| name.to_str()) != Some("Contents") {
        return Err(format!("not inside an app bundle: {}", exe.display()));
    }
    let app_root = contents
        .parent()
        .ok_or_else(|| format!("missing app root: {}", exe.display()))?;
    validate_macos_bundle_layout(app_root)?;
    Ok(app_root.to_path_buf())
}

/// Map bundle/fault state to the pinned mac boot token.
pub fn boot_failure_token(fault_hook: bool, bundle_ok: bool) -> Result<(), &'static str> {
    if fault_hook {
        return Err("CEF_BOOT_FAILED");
    }
    if !bundle_ok {
        return Err("CEF_BUNDLE_MISSING");
    }
    Ok(())
}

/// Load the CEF framework from inside the app bundle.
#[cfg(target_os = "macos")]
pub fn load_framework(helper: bool) -> Result<cef::library_loader::LibraryLoader, String> {
    let exe = std::env::current_exe().map_err(|error| format!("current exe: {error}"))?;
    let loader = cef::library_loader::LibraryLoader::new(&exe, helper);
    if !loader.load() {
        return Err("cef framework load failed".into());
    }
    Ok(loader)
}

/// CEF helper-process entry: load the framework and hand off to execute_process.
#[cfg(target_os = "macos")]
pub fn run_macos_helper() -> ! {
    let loader = match load_framework(true) {
        Ok(loader) => loader,
        Err(error) => {
            eprintln!("GALLERY_ERROR cef_child {error}");
            std::process::exit(1);
        }
    };
    let _ = cef::api_hash(cef::sys::CEF_API_VERSION_LAST, 0);
    let args = cef::args::Args::new();
    let app: &mut cef::App = Box::leak(Box::new(crate::EngineApp::new(crate::AppCore)));
    let ret = cef::execute_process(Some(args.as_main_args()), Some(app), std::ptr::null_mut());
    if ret == -1 {
        eprintln!("GALLERY_ERROR cef_child execute_process returned browser-process code");
        std::process::exit(1);
    }
    drop(loader);
    std::process::exit(ret.max(0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    static TEST_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn touch(path: &Path) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create dirs");
        }
        std::fs::write(path, b"x").expect("write file");
    }

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "omnilet-macos-bundle-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("create temp root");
        root
    }

    fn write_layout(root: &Path) {
        touch(&root.join("Contents/MacOS").join(MACOS_APP_NAME));
        touch(
            &root
                .join("Contents/Frameworks")
                .join(MACOS_FRAMEWORK)
                .join("Chromium Embedded Framework"),
        );
        for helper in MACOS_HELPERS {
            let app = root.join("Contents/Frameworks").join(format!("{helper}.app"));
            touch(&app.join("Contents/MacOS").join(helper));
            touch(&app.join("Contents/Info.plist"));
        }
    }

    #[test]
    fn macos_bundle_paths_require_framework_and_helpers() {
        let root = temp_root("complete");
        write_layout(&root);
        validate_macos_bundle_layout(&root).expect("complete layout accepted");

        let no_framework = temp_root("noframework");
        write_layout(&no_framework);
        std::fs::remove_file(
            no_framework
                .join("Contents/Frameworks")
                .join(MACOS_FRAMEWORK)
                .join("Chromium Embedded Framework"),
        )
        .expect("remove framework");
        let err = validate_macos_bundle_layout(&no_framework).expect_err("framework required");
        assert!(err.contains("framework"), "{err}");

        let no_helper = temp_root("nohelper");
        write_layout(&no_helper);
        let helper = no_helper
            .join("Contents/Frameworks")
            .join(format!("{}.app", MACOS_HELPERS[2]));
        std::fs::remove_dir_all(&helper).expect("remove helper app");
        let err = validate_macos_bundle_layout(&no_helper).expect_err("helper required");
        assert!(err.contains("helper"), "{err}");

        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&no_framework);
        let _ = std::fs::remove_dir_all(&no_helper);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn raw_binary_cef_boot_rejects_missing_bundle() {
        let _guard = TEST_ENV_LOCK.lock().unwrap();
        unsafe { std::env::remove_var("OMNILET_TEST_CEF_BOOT_FAIL") };
        let error = crate::CefBackend::boot_with(crate::BootOptions::default())
            .expect_err("raw binary must be rejected");
        assert!(error.to_string().contains("CEF_BUNDLE_MISSING"), "{error}");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn boot_failure_fault_hook_maps_to_cef_boot_failed() {
        assert_eq!(super::boot_failure_token(true, true), Err("CEF_BOOT_FAILED"));
        assert_eq!(super::boot_failure_token(false, false), Err("CEF_BUNDLE_MISSING"));
        assert_eq!(super::boot_failure_token(false, true), Ok(()));
        let _guard = TEST_ENV_LOCK.lock().unwrap();
        unsafe { std::env::set_var("OMNILET_TEST_CEF_BOOT_FAIL", "1") };
        let error = crate::CefBackend::boot_with(crate::BootOptions::default())
            .expect_err("fault hook must fail boot");
        unsafe { std::env::remove_var("OMNILET_TEST_CEF_BOOT_FAIL") };
        assert!(error.to_string().contains("CEF_BOOT_FAILED"), "{error}");
    }
}
