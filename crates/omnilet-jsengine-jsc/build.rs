use std::env;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

fn find_library() -> Option<PathBuf> {
    if let Ok(explicit) = env::var("OMNILET_JSC_LIB") {
        let path = PathBuf::from(explicit);
        if path.is_file() {
            return Some(path);
        }
    }
    let candidates = [
        "/usr/lib/x86_64-linux-gnu/libjavascriptcoregtk-4.0.so.18",
        "/lib/x86_64-linux-gnu/libjavascriptcoregtk-4.0.so.18",
        "/usr/lib/aarch64-linux-gnu/libjavascriptcoregtk-4.0.so.18",
        "/lib/aarch64-linux-gnu/libjavascriptcoregtk-4.0.so.18",
    ];
    candidates
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
}

fn main() {
    println!("cargo:rerun-if-env-changed=OMNILET_JSC_LIB");
    if env::var("CARGO_CFG_TARGET_OS").ok().as_deref() != Some("linux") {
        return;
    }
    let lib = find_library().expect(
        "libjavascriptcoregtk-4.0.so.18 not found; set OMNILET_JSC_LIB to the library path",
    );
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR missing"));
    let link = out.join("libjavascriptcoregtk-4.0.so");
    if link.exists() {
        let _ = fs::remove_file(&link);
    }
    symlink(&lib, &link).expect("failed to create JSC link symlink");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=dylib=javascriptcoregtk-4.0");
}
