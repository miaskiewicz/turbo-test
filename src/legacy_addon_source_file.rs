//! Keep script bytes out of Windows' bounded command line and own their entire lifetime.
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const MAX_SOURCE: usize = 4 * 1024 * 1024;

pub(super) struct SourceFile {
    directory: PathBuf,
    path: PathBuf,
    file: Option<File>,
}
impl SourceFile {
    pub(super) fn new(source: &str) -> Result<Self, String> {
        if source.len() > MAX_SOURCE {
            return Err("legacy addon worker source exceeds limit".into());
        }
        let directory = private_directory()?;
        let path = directory.join("worker.cjs");
        let mut guard = Self {
            directory,
            path,
            file: None,
        };
        let file = source_file(&guard.path).map_err(error)?;
        guard.file = Some(file);
        guard
            .file
            .as_mut()
            .unwrap()
            .write_all(source.as_bytes())
            .map_err(error)?;
        Ok(guard)
    }
    pub(super) fn path(&self) -> &Path {
        &self.path
    }
}
impl Drop for SourceFile {
    fn drop(&mut self) {
        self.file.take();
        let _ = std::fs::remove_file(&self.path);
        let _ = std::fs::remove_dir(&self.directory);
    }
}
fn error(error: io::Error) -> String {
    format!("legacy addon worker source: {error}")
}
fn private_directory() -> Result<PathBuf, String> {
    let mut random = [0u8; 32];
    getrandom::getrandom(&mut random)
        .map_err(|error| format!("legacy addon worker random path: {error}"))?;
    let id: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
    let path = std::env::temp_dir().join(format!("turbo-test-addon-{id}"));
    create_private_directory(&path).map_err(error)?;
    Ok(path)
}
fn create_private_directory(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new().mode(0o700).create(path)
    }
    #[cfg(not(unix))]
    {
        std::fs::create_dir(path)
    }
}
fn source_file(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // Node may read the source; other handles cannot acquire write access while we own it.
        options.share_mode(1);
    }
    options.open(path)
}

#[cfg(test)]
#[path = "legacy_addon_source_file_tests.rs"]
mod tests;
