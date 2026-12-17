// Per-app state root shared by permissions, storage, audit and update state
// (D37 cards 1, 2, 5). Lives outside the package tree so no file is servable
// through omnilet://app/.

use std::path::{Path, PathBuf};

/// Serializes env-mutating tests in this binary (tests otherwise run in parallel).
#[cfg(test)]
pub static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Base state directory. Override with OMNILET_STATE_DIR (tests/testlab use a
/// temp dir); otherwise XDG_STATE_HOME/omnilet or $HOME/.local/state/omnilet.
pub fn state_root() -> PathBuf {
    if let Some(v) = std::env::var_os("OMNILET_STATE_DIR")
        && !v.is_empty()
    {
        return PathBuf::from(v);
    }
    if let Some(v) = std::env::var_os("XDG_STATE_HOME")
        && !v.is_empty()
    {
        return PathBuf::from(v).join("omnilet");
    }
    if let Some(v) = std::env::var_os("HOME")
        && !v.is_empty()
    {
        return PathBuf::from(v).join(".local").join("state").join("omnilet");
    }
    std::env::temp_dir().join("omnilet-state")
}

pub fn app_state_dir_in(root: &Path, app_id: &str) -> PathBuf {
    root.join("apps").join(app_id)
}

pub fn app_state_dir(app_id: &str) -> PathBuf {
    app_state_dir_in(&state_root(), app_id)
}

/// Dev-unpacked has no signed appId; derive a path-safe identity from the dir name.
pub fn sanitize_dev_app_id(dir: &Path) -> String {
    let raw = dir.file_name().and_then(|n| n.to_str()).unwrap_or("dev");
    let mut out: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' })
        .take(128)
        .collect();
    if out.is_empty() || !out.as_bytes()[0].is_ascii_alphanumeric() {
        out.insert_str(0, "dev-");
        out.truncate(128);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_dev_app_id_is_path_safe() {
        assert_eq!(sanitize_dev_app_id(Path::new("/tmp/counter")), "counter");
        assert_eq!(sanitize_dev_app_id(Path::new("/tmp/a b!")), "a_b_");
        assert_eq!(sanitize_dev_app_id(Path::new("/")), "dev");
    }

    #[test]
    fn env_override_selects_state_root() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let old = std::env::var_os("OMNILET_STATE_DIR");
        let tmp = std::env::temp_dir().join(format!("omnilet-state-test-{}", std::process::id()));
        unsafe { std::env::set_var("OMNILET_STATE_DIR", &tmp) };
        assert_eq!(state_root(), tmp);
        assert_eq!(app_state_dir("demo"), tmp.join("apps").join("demo"));
        match old {
            Some(v) => unsafe { std::env::set_var("OMNILET_STATE_DIR", v) },
            None => unsafe { std::env::remove_var("OMNILET_STATE_DIR") },
        }
    }
}
