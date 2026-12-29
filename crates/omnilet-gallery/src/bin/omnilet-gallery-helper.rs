fn main() {
    #[cfg(target_os = "macos")]
    omnilet_cef::run_macos_helper();
    #[cfg(not(target_os = "macos"))]
    {
        eprintln!("GALLERY_ERROR cef_child helper is macOS-only");
        std::process::exit(1);
    }
}
