//! Minimal lite C ABI probe for G1 performance measurement (Phase 5 Task 5.1).
//! The lite C ABI dependency is feature-gated so workspace builds do not unify
//! both v8 and lite features into omnilet-abi; build the probe with `--features lite`.

#[cfg(feature = "lite")]
mod lite;

#[cfg(feature = "lite")]
fn main() -> std::process::ExitCode {
    lite::main()
}

#[cfg(not(feature = "lite"))]
fn main() -> std::process::ExitCode {
    eprintln!("omnilet-perf-probe requires --features lite");
    std::process::ExitCode::from(2)
}
