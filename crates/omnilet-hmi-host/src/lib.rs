//! Track H D3 HMI host surface: wgpu presentation, X11 window state, input, IME,
//! and accessibility models over the deterministic CPU renderer.

#[cfg(any(
    all(feature = "rquickjs", feature = "jsc"),
    all(feature = "rquickjs", feature = "v8"),
    all(feature = "jsc", feature = "v8"),
))]
compile_error!("engine features `rquickjs`, `jsc`, and `v8` are mutually exclusive; enable exactly one");
#[cfg(not(any(feature = "rquickjs", feature = "jsc", feature = "v8")))]
compile_error!("one engine feature is required: `rquickjs`, `jsc`, or `v8`");

pub mod accessibility;
#[doc(hidden)]
pub mod benchmark;
pub mod clipboard;
pub mod editor;
#[cfg(feature = "desktop")]
pub mod gpu;
#[cfg(feature = "desktop")]
mod gpu_probe;
pub mod host_input;
pub mod ime;
pub mod input;
pub mod perf;
pub mod keymap;
#[cfg(all(feature = "desktop", target_os = "macos"))]
pub mod macos_clipboard;
pub mod runtime;
pub mod session;
pub mod window;
#[cfg(feature = "desktop")]
pub mod winit_input;
#[cfg(feature = "desktop")]
pub mod x11_clipboard;
