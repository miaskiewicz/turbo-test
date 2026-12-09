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
mod tests {
    use super::*;
    #[test]
    fn generation_rejects_fresh_future_missing_and_nonregular_inputs() {
        let path = std::env::temp_dir().join(format!("tt-stamp-{}", std::process::id()));
        let now = SystemTime::now();
        std::fs::write(&path, "one").unwrap();
        assert_eq!(stamp_at(&path, now), None);
        assert_eq!(stamp_at(&path, SystemTime::UNIX_EPOCH), None);
        let later = SystemTime::now() + Duration::from_secs(4);
        let before = stamp_at(&path, later).unwrap();
        assert_eq!(stamp_at(&path, later), Some(before));
        let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
        std::fs::write(&path, "two").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(modified))
            .unwrap();
        assert_ne!(
            stamp_at(&path, SystemTime::now() + Duration::from_secs(4)),
            Some(before),
            "ctime detects restored-mtime rewrite"
        );
        std::fs::remove_file(&path).unwrap();
        assert_eq!(stamp_at(&path, later), None);
        assert_eq!(stamp_at(&std::env::temp_dir(), later), None);
    }
}
