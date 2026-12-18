//! Minimal lite C ABI probe for G1 performance measurement (Phase 5 Task 5.1).
//! Loads one signed package through C ABI v1, emits timestampable READY/FRAME
//! lines, and exits 0 after a clean destroy.

use omnilet_abi::{
    OM_EVENT_ERROR, OM_EVENT_FRAME, OM_EVENT_READY, OM_OK, OmAbiConfig, OmContainer,
    om_container_attach_view, om_container_create, om_container_destroy, om_container_open,
    om_container_set_event_callback,
};
use std::ffi::{CStr, CString, c_void};
use std::io::{self, Write};
use std::os::raw::c_char;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "Usage: omnilet-perf-probe --package <dir> --data-dir <dir>";

unsafe extern "C" fn on_event(_user_data: *mut c_void, kind: u32, message: *const c_char) {
    let text = if message.is_null() {
        String::new()
    } else {
        // SAFETY: ABI callback message is a valid NUL-terminated string for this call.
        unsafe { CStr::from_ptr(message) }.to_string_lossy().into_owned()
    };
    let line = match kind {
        OM_EVENT_READY => format!("READY {text}\n"),
        OM_EVENT_FRAME => format!("FRAME {text}\n"),
        OM_EVENT_ERROR => format!("ERROR {text}\n"),
        _ => format!("EVENT {kind} {text}\n"),
    };
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(line.as_bytes());
    let _ = stdout.flush();
}

fn parse_args(args: &[String]) -> Result<(String, String), String> {
    let mut package = None;
    let mut data_dir = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--package" => match args.get(i + 1) {
                Some(value) => {
                    package = Some(value.clone());
                    i += 2;
                }
                None => return Err("missing value for --package".into()),
            },
            "--data-dir" => match args.get(i + 1) {
                Some(value) => {
                    data_dir = Some(value.clone());
                    i += 2;
                }
                None => return Err("missing value for --data-dir".into()),
            },
            "-h" | "--help" => return Err("help".into()),
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    match (package, data_dir) {
        (Some(package), Some(data_dir)) => Ok((package, data_dir)),
        (None, _) => Err("missing --package".into()),
        (_, None) => Err("missing --data-dir".into()),
    }
}

fn cstring(value: &str, label: &str) -> Result<CString, String> {
    CString::new(value).map_err(|_| format!("{label} contains NUL byte"))
}

fn run(package: &str, data_dir: &str) -> ExitCode {
    let data_path = Path::new(data_dir);
    if let Err(err) = std::fs::create_dir_all(data_path) {
        eprintln!("PERF_PROBE_FAILED: data dir: {err}");
        return ExitCode::from(1);
    }
    let data_c = match cstring(data_dir, "data-dir") {
        Ok(value) => value,
        Err(err) => {
            eprintln!("PERF_PROBE_FAILED: {err}");
            return ExitCode::from(1);
        }
    };
    let package_c = match cstring(package, "package") {
        Ok(value) => value,
        Err(err) => {
            eprintln!("PERF_PROBE_FAILED: {err}");
            return ExitCode::from(1);
        }
    };
    let config = OmAbiConfig {
        struct_size: std::mem::size_of::<OmAbiConfig>() as u32,
        data_dir: data_c.as_ptr(),
    };
    let mut container: *mut OmContainer = std::ptr::null_mut();
    if om_container_create(&config, &mut container) != OM_OK {
        eprintln!("PERF_PROBE_FAILED: create");
        return ExitCode::from(1);
    }
    let setup = om_container_set_event_callback(container, Some(on_event), std::ptr::null_mut());
    let attach = if setup == OM_OK {
        om_container_attach_view(container, std::ptr::dangling_mut::<c_void>())
    } else {
        setup
    };
    let result = if attach == OM_OK {
        om_container_open(container, package_c.as_ptr())
    } else {
        attach
    };
    let destroy = om_container_destroy(container);
    if result != OM_OK || destroy != OM_OK {
        eprintln!("PERF_PROBE_FAILED: open/destroy rc={result}/{destroy}");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_args(&args) {
        Ok((package, data_dir)) => run(&package, &data_dir),
        Err(message) if message == "help" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
