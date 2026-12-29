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

/// CEF helper-process entry: load the framework and hand off to execute_process.
#[cfg(target_os = "macos")]
pub fn run_macos_helper() -> ! {
    let exe = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("GALLERY_ERROR cef_child current_exe failed: {error}");
            std::process::exit(1);
        }
    };
    let loader = cef::library_loader::LibraryLoader::new(&exe, true);
    if !loader.load() {
        eprintln!("GALLERY_ERROR cef_child framework load failed");
        std::process::exit(1);
    }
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
}
