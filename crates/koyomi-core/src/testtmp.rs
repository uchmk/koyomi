//! Scratch folders for the tests. The folder is removed when the guard drops, also when the test panics, so
//! nothing piles up in `%TEMP%`. Declare the guard before anything that keeps files open in it (a database, an
//! engine, a handle): locals drop in reverse order, so it goes last.
//!
//! On Windows a folder cannot go while a file in it is open, and a runner's child process or a thread that is
//! still winding down may hold one for a moment, so the removal is tried again for a few seconds. A background
//! writer (a runner's history, a settings file) may also write after its owner is gone and make the folder again,
//! so the folder has to stay gone for a short while before the guard lets go.

use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// A new empty folder under the system temp folder, named `koyomi-<name>-<random>`. It derefs to its path.
pub struct Tmp(PathBuf);

pub fn tmp(name: &str) -> Tmp {
    let dir = tempfile::Builder::new().prefix(&format!("koyomi-{name}-")).tempdir().expect("create a scratch folder");
    Tmp(dir.keep())
}

impl Deref for Tmp {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Tmp {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        const SETTLE: Duration = Duration::from_millis(100);
        // Let a writer that was started just before the drop finish: one that meets the removal retries later.
        std::thread::sleep(Duration::from_millis(100));
        let end = Instant::now() + Duration::from_secs(5);
        let mut gone_since: Option<Instant> = None;
        loop {
            if self.0.exists() {
                gone_since = None;
                let _ = std::fs::remove_dir_all(&self.0);
                if self.0.exists() && Instant::now() >= end {
                    eprintln!("warning: could not remove the scratch folder {}", self.0.display());
                    break;
                }
            } else if gone_since.get_or_insert_with(Instant::now).elapsed() >= SETTLE {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}
