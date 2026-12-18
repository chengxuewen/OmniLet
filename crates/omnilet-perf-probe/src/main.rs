//! Minimal C ABI probe for G1/G2 performance measurement (Phase 5 Task 5.1, D47).
//! The engine feature is compile-time gated so workspace builds do not unify
//! both v8 and lite features into omnilet-abi; build the probe with
//! `--features lite` or `--features standard`.

#[cfg(all(feature = "lite", feature = "standard"))]
compile_error!("features `lite` and `standard` are mutually exclusive");

#[cfg(any(feature = "lite", feature = "standard"))]
mod probe;

#[cfg(any(feature = "lite", feature = "standard"))]
fn main() -> std::process::ExitCode {
    probe::main()
}

#[cfg(not(any(feature = "lite", feature = "standard")))]
fn main() -> std::process::ExitCode {
    eprintln!("omnilet-perf-probe requires --features lite or --features standard");
    std::process::ExitCode::from(2)
}
