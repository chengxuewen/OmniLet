// Launch supervisor (D37 card 4): counts pre-ready failures and rolls back on 3.

use crate::update;
use omnilet_container::{state, verify};
use std::path::Path;

/// Run the supervised child (raw args minus --supervise). Exit code is propagated.
pub fn run_supervised(slot: &Path, raw_args: &[String]) -> i32 {
    let meta = match verify::verify_package(slot) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    let app_id = meta.app_id.clone();
    let state_dir = state::app_state_dir(&app_id);
    let marker = state_dir.join("ready.marker");
    let _ = std::fs::remove_file(&marker);

    let mut st = update::load_state(&app_id)
        .unwrap_or_else(|| update::AppState::fresh(meta.version.clone(), None));
    st.attempts = st.attempts.saturating_add(1);
    if let Err(e) = update::save_state(&app_id, &st) {
        eprintln!("error: {e}");
        return 1;
    }
    update::append_event(
        &app_id,
        "launch-attempt",
        serde_json::json!({"version": meta.version, "attempt": st.attempts}),
    );

    let child_args: Vec<String> = raw_args
        .iter()
        .skip(1)
        .filter(|a| a.as_str() != "--supervise")
        .cloned()
        .collect();
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("error: UPDATE_SUPERVISOR: {e}");
            return 1;
        }
    };
    let status = std::process::Command::new(exe)
        .args(&child_args)
        .env("OMNILET_READY_MARKER", &marker)
        .status();
    let code = match status {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("error: UPDATE_SUPERVISOR: spawn failed: {e}");
            1
        }
    };
    let ready = marker.exists();

    if ready && code == 0 {
        st.attempts = 0;
        st.last_failure = None;
        let _ = update::save_state(&app_id, &st);
        update::append_event(&app_id, "ready", serde_json::json!({"version": meta.version}));
        return 0;
    }

    st.last_failure = Some(format!("pre-ready failure (rc={code})"));
    update::append_event(
        &app_id,
        "launch-failed",
        serde_json::json!({"version": meta.version, "attempts": st.attempts, "rc": code, "ready": ready}),
    );
    let _ = std::fs::remove_file(&marker);
    if st.attempts >= 3 && st.previous.is_some() {
        match update::rollback_to_previous(slot, &app_id, &meta.version) {
            Ok(prev) => {
                eprintln!("UPDATE_ROLLED_BACK from {} to {}", meta.version, prev);
                return code;
            }
            Err(e) => eprintln!("error: {e}"),
        }
    }
    let _ = update::save_state(&app_id, &st);
    code
}
