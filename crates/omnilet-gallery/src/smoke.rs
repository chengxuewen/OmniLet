//! Check/smoke mode implementations (expanded by Tasks 4-6).

use crate::backend;
use crate::GalleryError;

pub fn print_backends(entries: &[backend::BackendEntry]) {
    for entry in entries {
        let status = if entry.enabled { "enabled" } else { "disabled" };
        let reason = if entry.reason.is_empty() {
            String::new()
        } else {
            format!(" reason={}", entry.reason)
        };
        println!(
            "BACKEND id={} kind={} label={} status={}{}",
            entry.id,
            match entry.kind {
                backend::BackendKind::Native => "native",
                backend::BackendKind::Web => "web",
            },
            entry.label,
            status,
            reason
        );
    }
}

pub fn list_backends() -> Result<(), GalleryError> {
    let entries = backend::probe_native_entries();
    print_backends(&entries);
    Ok(())
}
