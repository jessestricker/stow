#![allow(deprecated)]
use std::{
    fs::{create_dir_all, soft_link, write},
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

#[test]
fn sync_skips_non_regular_files_in_stow_dir() {
    let ctx = setup();
    soft_link("some-link-target", ctx.stow_dir.join("file")).unwrap();

    ctx.stow.sync().unwrap();

    assert!(!ctx.link_dir.join("file").try_exists().unwrap(),);
}

#[test]
fn sync_aborts_when_link_file_already_exists_as_regular_file() {
    let ctx = setup();
    create_empty_file(&ctx.stow_dir.join("file")).unwrap();
    create_empty_file(&ctx.link_dir.join("file")).unwrap();

    let res = ctx.stow.sync();

    assert!(res.is_err_and(|err| format!("{err}").to_lowercase().contains("conflict")));
    assert!(
        ctx.link_dir
            .join("file")
            .symlink_metadata()
            .unwrap()
            .is_file()
    );
}

#[test]
fn sync_aborts_when_link_file_already_exists_link_to_different_target() {
    let ctx = setup();
    create_empty_file(&ctx.stow_dir.join("file")).unwrap();
    soft_link("incorrect-target", ctx.link_dir.join("file")).unwrap();

    let res = ctx.stow.sync();

    assert!(res.is_err_and(|err| format!("{err}").to_lowercase().contains("conflict")));
    assert_eq!(
        &ctx.link_dir.join("file").read_link().unwrap(),
        "incorrect-target"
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
