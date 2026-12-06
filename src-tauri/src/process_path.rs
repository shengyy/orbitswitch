//! Read executable paths from the OS and match them to a discovered client installation.

use std::path::Path;
use sysinfo::{ProcessRefreshKind, RefreshKind, System, UpdateKind};

pub fn snapshot() -> std::io::Result<System> {
    let processes = ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet);
    System::new_with_specifics(RefreshKind::nothing().with_processes(processes))
        .map_err(std::io::Error::other)
}

pub fn matches(expected: &Path, actual: &Path) -> bool {
    if expected == actual {
        return true;
    }
    #[cfg(windows)]
    if let (Some(left), Some(right)) = (expected.file_name(), actual.file_name()) {
        // Most entries in a process scan belong to unrelated apps. Only consult
        // the filesystem for plausible matches, using its actual casing rules.
        if left.is_ascii() && right.is_ascii() && !left.eq_ignore_ascii_case(right) {
            return false;
        }
        if let (Ok(left), Ok(right)) = (expected.canonicalize(), actual.canonicalize()) {
            return left == right;
        }
    }
    false
}

pub fn within(root: &Path, exe: &Path) -> bool {
    #[cfg(windows)]
    {
        exe.starts_with(root) || exe.ancestors().skip(1).any(|dir| matches(root, dir))
    }
    #[cfg(not(windows))]
    exe.starts_with(root)
}
