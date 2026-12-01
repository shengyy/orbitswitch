//! Match executable paths reported by the OS to the discovered client installation.

use std::path::Path;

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
    if exe.starts_with(root) {
        return true;
    }
    #[cfg(windows)]
    {
        exe.ancestors().skip(1).any(|dir| matches(root, dir))
    }
    #[cfg(not(windows))]
    false
}
