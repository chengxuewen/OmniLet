//! Track H D1 headless HMI renderer: layout, DisplayList submission, and input hit testing.

pub mod canvas;
pub mod dynamic;
mod dynamic_input;
pub mod font;
mod font5x7;
pub mod input;
pub mod layout;
pub mod renderer;

// The skia-safe 0.159.0 prebuilt Linux archive references glibc's
// __libc_single_threaded (introduced in glibc 2.32); this fixed Ubuntu 20.04
// host has glibc 2.31. A zero value selects the multi-thread-safe path.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[used]
#[unsafe(no_mangle)]
static __libc_single_threaded: u8 = 0;
