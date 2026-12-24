//! What the tests share: the folder a test makes its repositories, clones and worktrees in.

use std::ffi::OsStr;
use std::ops::Deref;
use std::path::{Path, PathBuf};

/// A folder of one test's own, `rhizoid-KIND-test-...` under the temp folder: a name no other test or run has, the
/// folder gone with everything in it when this is dropped, on a failing test too. Keep it for as long as anything in
/// it is used.
pub struct TestDir {
    /// Canonical, so that what rhizoid and git print compares with it.
    path: PathBuf,
    _made: tempfile::TempDir,
}

impl TestDir {
    pub fn new(kind: &str) -> Self {
        let made =
            tempfile::Builder::new().prefix(&format!("rhizoid-{kind}-test-")).tempdir().unwrap();
        Self { path: std::fs::canonicalize(made.path()).unwrap(), _made: made }
    }
}

impl Deref for TestDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.path
    }
}

impl AsRef<Path> for TestDir {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}

impl AsRef<OsStr> for TestDir {
    fn as_ref(&self) -> &OsStr {
        self.path.as_os_str()
    }
}
