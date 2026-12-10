//! Conservative file generations for bounded positive read memos.
use std::path::Path;
#[cfg(unix)]
use std::time::Duration;
use std::time::SystemTime;

#[cfg(unix)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Stamp {
    device: u64,
    inode: u64,
    size: u64,
    modified: (i64, i64),
    changed: (i64, i64),
    mode: u32,
}

#[cfg(not(unix))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Stamp;

pub(crate) fn stamp(path: &Path) -> Option<Stamp> {
    stamp_at(path, SystemTime::now())
}

#[cfg(unix)]
pub(crate) fn stamp_at(path: &Path, now: SystemTime) -> Option<Stamp> {
    use std::os::unix::fs::MetadataExt;
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    stable_times(&meta, now)?;
    Some(Stamp {
        device: meta.dev(),
        inode: meta.ino(),
        size: meta.len(),
        modified: (meta.mtime(), meta.mtime_nsec()),
        changed: (meta.ctime(), meta.ctime_nsec()),
        mode: meta.mode(),
    })
}

#[cfg(unix)]
fn changed_at(meta: &std::fs::Metadata) -> Option<SystemTime> {
    use std::os::unix::fs::MetadataExt;
    SystemTime::UNIX_EPOCH.checked_add(Duration::new(
        meta.ctime().try_into().ok()?,
        meta.ctime_nsec().try_into().ok()?,
    ))
}
#[cfg(unix)]
fn aged(time: SystemTime, now: SystemTime) -> bool {
    now.duration_since(time)
        .is_ok_and(|age| age >= Duration::from_secs(2))
}
#[cfg(unix)]
fn stable_times(meta: &std::fs::Metadata, now: SystemTime) -> Option<()> {
    if !aged(meta.modified().ok()?, now) {
        return None;
    }
    if !aged(changed_at(meta)?, now) {
        return None;
    }
    Some(())
}

#[cfg(not(unix))]
pub(crate) fn stamp_at(_: &Path, _: SystemTime) -> Option<Stamp> {
    None
}

#[cfg(all(test, unix))]
#[path = "stable_file_tests.rs"]
mod tests;
