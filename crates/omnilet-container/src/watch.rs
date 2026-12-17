//! Bounded, debounced watch/hot-reload state for the windowed dev shell.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, UNIX_EPOCH};

pub const WATCH_MAX_ENTRIES: usize = 512;
pub const WATCH_MAX_DEPTH: usize = 8;
pub const WATCH_DEBOUNCE: Duration = Duration::from_millis(300);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchError {
    TooManyEntries { limit: usize },
    TooDeep { limit: usize },
    Io(String),
}

impl std::fmt::Display for WatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WatchError::TooManyEntries { limit } => write!(f, "watch entry limit exceeded ({limit})"),
            WatchError::TooDeep { limit } => write!(f, "watch depth limit exceeded ({limit})"),
            WatchError::Io(e) => write!(f, "watch io error: {e}"),
        }
    }
}

fn fnv1a(hash: u64, bytes: &[u8]) -> u64 {
    let mut h = hash;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn walk(
    dir: &Path,
    rel: &Path,
    depth: usize,
    max_entries: usize,
    max_depth: usize,
    count: &mut usize,
    hash: &mut u64,
) -> Result<(), WatchError> {
    let entries = fs::read_dir(dir).map_err(|e| WatchError::Io(e.to_string()))?;
    let mut items = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| WatchError::Io(e.to_string()))?;
        items.push(entry);
    }
    items.sort_by_key(|e| e.file_name());
    for entry in items {
        let child_depth = depth + 1;
        if child_depth > max_depth {
            return Err(WatchError::TooDeep { limit: max_depth });
        }
        let path = entry.path();
        let child_rel = rel.join(entry.file_name());
        let meta = fs::symlink_metadata(&path).map_err(|e| WatchError::Io(e.to_string()))?;
        if meta.file_type().is_dir() {
            walk(&path, &child_rel, child_depth, max_entries, max_depth, count, hash)?;
            continue;
        }
        *count += 1;
        if *count > max_entries {
            return Err(WatchError::TooManyEntries { limit: max_entries });
        }
        let rel_bytes = child_rel.to_string_lossy();
        *hash = fnv1a(*hash, rel_bytes.as_bytes());
        *hash = fnv1a(*hash, &meta.len().to_le_bytes());
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        *hash = fnv1a(*hash, &mtime.to_le_bytes());
    }
    Ok(())
}

/// Snapshot a directory tree as a deterministic signature, bounded by entry/depth limits.
pub fn snapshot_bounded(root: &Path, max_entries: usize, max_depth: usize) -> Result<u64, WatchError> {
    if !root.is_dir() {
        return Err(WatchError::Io(format!("not a directory: {}", root.display())));
    }
    let mut count = 0usize;
    let mut hash = 0xcbf29ce484222325u64;
    let rel = PathBuf::new();
    walk(root, &rel, 0, max_entries, max_depth, &mut count, &mut hash)?;
    Ok(hash)
}

pub fn snapshot(root: &Path) -> Result<u64, WatchError> {
    snapshot_bounded(root, WATCH_MAX_ENTRIES, WATCH_MAX_DEPTH)
}

/// Trailing-edge debounce: fires once after the new signature stays quiet for `quiet`.
pub struct ChangeDebounce {
    stable: u64,
    candidate: u64,
    since: Option<Instant>,
}

impl ChangeDebounce {
    pub fn new(initial: u64) -> Self {
        Self { stable: initial, candidate: initial, since: None }
    }

    pub fn observe(&mut self, sig: u64, now: Instant, quiet: Duration) -> bool {
        if sig == self.stable {
            self.candidate = sig;
            self.since = None;
            return false;
        }
        if sig != self.candidate {
            self.candidate = sig;
            self.since = Some(now);
            return false;
        }
        let Some(start) = self.since else { return false };
        if now.duration_since(start) >= quiet {
            self.stable = sig;
            self.since = None;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn temp_dir(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("omnilet-watch-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn snapshot_changes_when_a_file_changes() {
        let dir = temp_dir("change");
        fs::write(dir.join("a.txt"), b"one").unwrap();
        let s1 = snapshot(&dir).unwrap();
        fs::write(dir.join("a.txt"), b"two-two").unwrap();
        let s2 = snapshot(&dir).unwrap();
        assert_ne!(s1, s2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn snapshot_is_bounded_by_entry_and_depth_limits() {
        let dir = temp_dir("bounds");
        fs::write(dir.join("a.txt"), b"a").unwrap();
        fs::write(dir.join("b.txt"), b"b").unwrap();
        assert_eq!(
            snapshot_bounded(&dir, 1, 8),
            Err(WatchError::TooManyEntries { limit: 1 })
        );
        let nested = dir.join("n1").join("n2");
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join("c.txt"), b"c").unwrap();
        assert_eq!(
            snapshot_bounded(&dir, 100, 1),
            Err(WatchError::TooDeep { limit: 1 })
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn debounce_waits_for_quiet_period_and_fires_once() {
        let t0 = Instant::now();
        let mut d = ChangeDebounce::new(10);
        assert!(!d.observe(20, t0, Duration::from_millis(300)));
        assert!(!d.observe(20, t0 + Duration::from_millis(200), Duration::from_millis(300)));
        assert!(d.observe(20, t0 + Duration::from_millis(320), Duration::from_millis(300)));
        assert!(!d.observe(20, t0 + Duration::from_millis(500), Duration::from_millis(300)));
    }

    #[test]
    fn debounce_resets_when_signature_changes_before_quiet() {
        let t0 = Instant::now();
        let mut d = ChangeDebounce::new(10);
        assert!(!d.observe(20, t0, Duration::from_millis(300)));
        assert!(!d.observe(21, t0 + Duration::from_millis(200), Duration::from_millis(300)));
        assert!(!d.observe(21, t0 + Duration::from_millis(350), Duration::from_millis(300)));
        assert!(d.observe(21, t0 + Duration::from_millis(520), Duration::from_millis(300)));
    }
}
