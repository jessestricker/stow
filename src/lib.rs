use std::{
    fs::create_dir_all,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use anyhow::anyhow;
use log::warn;
use walkdir::{DirEntry, WalkDir};

use crate::sys::ensure_symlink_file;

mod sys;

#[derive(Debug)]
pub struct Stow {
    stow_dir: PathBuf,
    link_dir: PathBuf,
}

impl Stow {
    pub fn new(stow_dir: &Path, link_dir: PathBuf) -> Result<Self, anyhow::Error> {
        // TODO: check that link dir is not a sub-dir of stow dir
        Ok(Self {
            stow_dir: stow_dir.canonicalize()?,
            link_dir,
        })
    }

    pub fn stow_dir(&self) -> &Path {
        &self.stow_dir
    }

    pub fn link_dir(&self) -> &Path {
        &self.link_dir
    }

    pub fn add(&self, _file: &Path) -> Result<(), anyhow::Error> {
        todo!()
    }

    pub fn remove(&self, _file: &Path) -> Result<(), anyhow::Error> {
        todo!()
    }

    pub fn sync(&self) -> Result<(), anyhow::Error> {
        // First pass: check for conflicts.
        let mut conflicts_encountered = false;
        for item in self.walk() {
            let (stow_entry, link_file) = item?;
            let has_conflict = has_conflict(stow_entry.path(), &link_file)?;
            if has_conflict {
                warn!("Path {:?} already exists in link directory.", link_file);
                conflicts_encountered = true;
            }
        }
        if conflicts_encountered {
            return Err(anyhow!("Conflicts encountered, aborting."));
        }

        // Second pass: create missing links.
        for item in self.walk() {
            let (stow_entry, link_file) = item?;
            if let Some(link_file_parent) = link_file.parent() {
                create_dir_all(link_file_parent)?;
            }
            ensure_symlink_file(stow_entry.path(), &link_file)?;
        }

        Ok(())
    }

    pub fn clean(&self) -> Result<(), anyhow::Error> {
        todo!()
    }

    fn walk(&self) -> impl Iterator<Item = Result<(DirEntry, PathBuf), std::io::Error>> {
        WalkDir::new(&self.stow_dir)
            .follow_links(false)
            .follow_root_links(false)
            .sort_by_file_name()
            .into_iter()
            .filter(|entry| match entry {
                // Keep regular files and errors.
                Ok(entry) if entry.file_type().is_file() => true,
                Err(_) => true,
                // Skip dirs and non-regular files.
                Ok(entry) => {
                    if !entry.file_type().is_dir() {
                        warn!("Skipping non-regular file {:?}.", entry.path());
                    }
                    false
                }
            })
            .map(|entry| {
                let entry = entry?;
                let link_file = self.link_dir.join(entry.relative_path());
                Ok((entry, link_file))
            })
    }
}

fn has_conflict(stow_file: &Path, link_file: &Path) -> Result<bool, std::io::Error> {
    match link_file.read_link() {
        Ok(target) => Ok(target != stow_file),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(false),
        Err(err) if err.kind() == ErrorKind::InvalidInput => Ok(true),
        Err(err) => Err(err),
    }
}
