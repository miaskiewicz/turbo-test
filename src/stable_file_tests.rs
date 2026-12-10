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
    // Exercise a truly cacheable file across coarse filesystem clock ticks.
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(stamp(&path), Some(before));
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    std::fs::write(&path, "two").unwrap();
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(modified))
        .unwrap();
    assert_eq!(
        std::fs::metadata(&path).unwrap().modified().unwrap(),
        modified
    );
    assert_eq!(stamp(&path), None, "fresh ctime prevents a cache hit");
    assert_ne!(
        stamp_at(&path, SystemTime::now() + Duration::from_secs(4)),
        Some(before),
        "ctime detects restored-mtime rewrite"
    );
    std::fs::remove_file(&path).unwrap();
    assert_eq!(stamp_at(&path, later), None);
    assert_eq!(stamp_at(&std::env::temp_dir(), later), None);
}

#[test]
fn old_mtime_does_not_make_a_fresh_change_cacheable() {
    let path = std::env::temp_dir().join(format!("tt-stamp-ctime-{}", std::process::id()));
    let file = std::fs::File::create(&path).unwrap();
    file.set_times(std::fs::FileTimes::new().set_modified(SystemTime::UNIX_EPOCH))
        .unwrap();
    let now = SystemTime::now();
    assert!(aged(
        std::fs::metadata(&path).unwrap().modified().unwrap(),
        now
    ));
    assert_eq!(stamp_at(&path, now), None);
    assert!(stamp_at(&path, now + Duration::from_secs(4)).is_some());
    std::fs::remove_file(path).unwrap();
}
