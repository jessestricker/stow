use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Stow {
    stow_dir: PathBuf,
    link_dir: PathBuf,
}

impl Stow {
    pub fn new(stow_dir: PathBuf, link_dir: PathBuf) -> Self {
        Self { stow_dir, link_dir }
    }

    pub fn stow_dir(&self) -> &Path {
        &self.stow_dir
    }

    pub fn link_dir(&self) -> &Path {
        &self.link_dir
    }

    pub fn add(&self, _file: &Path) {
        todo!()
    }

    pub fn remove(&self, _file: &Path) {
        todo!()
    }

    pub fn sync(&self, _clean: bool) {
        todo!()
    }

    pub fn clean(&self) {
        todo!()
    }
}
