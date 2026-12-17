fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // CEF-03 distribution layout: bin/omnilet-container.bin finds ../lib/libcef.so without LD_LIBRARY_PATH.
    println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN/../lib");
}
