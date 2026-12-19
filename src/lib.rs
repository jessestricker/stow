use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
};

use log::{error, warn};
use walkdir::{DirEntry, WalkDir};

use crate::sys::ensure_symlink_file;

mod sys;

#[derive(Debug)]
pub struct Stow {
    stow_dir: PathBuf,
    link_dir: PathBuf,
}

impl Stow {
    pub fn new(stow_dir: PathBuf, link_dir: PathBuf) -> Self {
        // TODO: check that link dir is not a sub-dir of stow dir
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

    pub fn sync(&self) -> Result<(), std::io::Error> {
        // first pass: check for conflicts
        let mut conflicts_encountered = false;
        self.walk(|stow_file, link_file| {
            match link_file.read_link() {
                Ok(target) => {
                    if target != stow_file.path() {
                        conflicts_encountered = true;
                        warn!("Path {:?} already exists in link directory.", link_file);
                    }
                }
                Err(err) if err.kind() == ErrorKind::NotFound => {
                    // ignore
                }
                Err(err) => return Err(err),
            };
            Ok(())
        })?;

        if conflicts_encountered {
            error!("Conflicts encountered, aborting.");
            return Ok(());
        }

        // second pass: create missing links
        self.walk(|stow_file, link_file| ensure_symlink_file(stow_file.path(), &link_file))?;

        Ok(())
    }

    pub fn clean(&self) {
        todo!()
    }

    fn iter(&self) -> impl Iterator<Item = Result<(DirEntry, PathBuf), std::io::Error>> {
        iter_files_recursive(&self.stow_dir).map(|stow_entry| {
            stow_entry.map(|stow_entry| {
                let link_file = self.link_dir.join(stow_entry.relative_path());
                (stow_entry, link_file)
            })
        })
    }

    fn walk<F>(&self, mut handler: F) -> Result<(), std::io::Error>
    where
        F: FnMut(DirEntry, PathBuf) -> Result<(), std::io::Error>,
    {
        self.iter().try_for_each(|item| {
            let (stow_entry, link_file) = item?;
            handler(stow_entry, link_file)?;
            Ok(())
        })
    }
}

fn iter_files_recursive(dir: &Path) -> impl Iterator<Item = Result<DirEntry, std::io::Error>> {
    WalkDir::new(dir)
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
        // Convert errors into std::io::Error.
        .map(|item| Ok(item?))
}
