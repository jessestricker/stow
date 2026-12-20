use std::{
    fs::{create_dir_all, write},
    path::{Path, PathBuf},
};

use stow::Stow;
use tempfile::{TempDir, tempdir};

#[test]
fn sync_is_noop_for_empty_stow_dir() {
    let ctx = setup();

    ctx.stow.sync().unwrap();

    assert_eq!(ctx.link_dir.read_dir().unwrap().count(), 0);
}

#[test]
fn sync_creates_links_recursively() {
    let ctx = setup();
    create_empty_file(&ctx.stow_dir.join("file")).unwrap();
    create_empty_file(&ctx.stow_dir.join("dir/file")).unwrap();

    ctx.stow.sync().unwrap();

    assert_eq!(
        ctx.link_dir.join("file").read_link().unwrap(),
        ctx.stow_dir.join("file")
    );
    assert_eq!(
        ctx.link_dir.join("dir/file").read_link().unwrap(),
        ctx.stow_dir.join("dir/file")
    );
}

struct TestContext {
    _tmp_stow_dir: TempDir,
    _tmp_link_dir: TempDir,
    pub stow_dir: PathBuf,
    pub link_dir: PathBuf,
    pub stow: Stow,
}

fn setup() -> TestContext {
    let tmp_stow_dir = tempdir().unwrap();
    let tmp_link_dir = tempdir().unwrap();
    let stow_dir = tmp_stow_dir.path().to_path_buf();
    let link_dir = tmp_link_dir.path().to_path_buf();
    let stow = Stow::new(&stow_dir, link_dir.clone()).unwrap();
    TestContext {
        _tmp_stow_dir: tmp_stow_dir,
        _tmp_link_dir: tmp_link_dir,
        stow_dir,
        link_dir,
        stow,
    }
}

fn create_empty_file(path: &Path) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent() {
        create_dir_all(parent)?;
    }
    write(path, "")
}
