use std::path::Path;
use std::path::PathBuf;

use anyhow::Context;
use anyhow::Result;

use crate::git::git;

pub struct Paths {
    pub root: PathBuf,
    pub state: PathBuf,
    pub results: PathBuf,
}

impl Paths {
    pub fn discover() -> Result<Self> {
        let common = PathBuf::from(git(
            Path::new("."),
            ["rev-parse", "--path-format=absolute", "--git-common-dir"],
        )?);
        let root = common
            .parent()
            .context("the git directory has no parent")?
            .to_path_buf();

        Ok(Self {
            state: root.join(".harness"),
            results: root.join("results"),
            root,
        })
    }

    pub fn datasets(&self, generator: &str) -> PathBuf {
        self.state.join("datasets").join(generator)
    }
}
