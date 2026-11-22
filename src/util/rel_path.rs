use std::fmt;

use camino::{Utf8Path, Utf8PathBuf};
use derive_more::AsRef;

use crate::util::arc_path::ArcPath;



#[derive(Debug, Clone, PartialEq, Eq, AsRef)]
pub struct RelPath(Box<Utf8Path>);

impl RelPath {
    pub fn from(rel_path: &str) -> Self {
        Self(rel_path.into())
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl From<&RelPath> for object_store::path::Path {
    fn from(rel_path: &RelPath) -> Self {
        object_store::path::Path::from(rel_path.as_str())
    }
}
impl fmt::Display for RelPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}




#[derive(Debug)]
pub struct RelPathManager {
    root: ArcPath,
}

impl RelPathManager {
    pub fn new(root: ArcPath) -> Self {
        Self { root }
    }

    pub fn strip(&self, abs_path: &Utf8Path) -> Option<RelPath> {
        let rel_path = abs_path.strip_prefix(self.root.as_std_path()).ok()?;
        let rel_path = RelPath(Box::from(rel_path));
        Some(rel_path)
    }

    pub fn join(&self, rel_path: &RelPath) -> Utf8PathBuf {
        self.root.join(rel_path.as_ref())
    }

    pub fn join_str(&self, rel_path: &str) -> Utf8PathBuf {
        self.root.join(rel_path)
    }

    pub fn root(&self) -> &ArcPath {
        &self.root
    }
}