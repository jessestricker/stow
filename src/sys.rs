use std::{io::ErrorKind, path::Path};

/// Creates a symbolic link from `link` to `original`,
/// but without failing if such a symbolic link already exists.
///
/// On Windows, `original` must be a regular file.
pub fn ensure_symlink_file(original: &Path, link: &Path) -> Result<(), std::io::Error> {
    let result = symlink_file(original, link);
    if let Err(ref err) = result
        && err.kind() == ErrorKind::AlreadyExists
        && let Ok(target) = link.read_link().as_ref()
        && target == original
    {
        return Ok(());
    }
    result
}

/// Creates a symbolic link from `link` to `original`.
///
/// On Windows, `original` must be a regular file.
fn symlink_file(original: &Path, link: &Path) -> Result<(), std::io::Error> {
    #[cfg(unix)]
    return std::os::unix::fs::symlink(original, link);
    #[cfg(windows)]
    return std::os::windows::fs::symlink_file(original, link);
}

#[cfg(test)]
mod tests {
    use std::fs::{create_dir, write};

    use tempfile::tempdir;

    use super::*;

    #[test]
    fn ensure_symlink_file_creates_link_if_missing() {
        let tmpdir = tempdir().unwrap();
        let link = tmpdir.path().join("link");
        let original = tmpdir.path().join("original");

        ensure_symlink_file(&original, &link).unwrap();

        assert_eq!(link.read_link().unwrap(), original);
    }

    #[test]
    fn ensure_symlink_file_does_not_fail_if_link_already_points_to_original() {
        let tmpdir = tempdir().unwrap();
        let link = tmpdir.path().join("link");
        let original = tmpdir.path().join("original");
        symlink_file(&original, &link).unwrap();

        ensure_symlink_file(&original, &link).unwrap();

        assert_eq!(link.read_link().unwrap(), original);
    }

    #[test]
    fn ensure_symlink_file_fails_if_link_is_not_a_symlink() {
        let tmpdir = tempdir().unwrap();
        let link = tmpdir.path().join("link");
        let original = tmpdir.path().join("original");
        write(&link, "contents").unwrap();

        let res = ensure_symlink_file(&original, &link);

        assert!(res.is_err_and(|err| err.kind() == ErrorKind::AlreadyExists));
    }

    #[test]
    fn ensure_symlink_file_fails_if_link_is_a_symlink_to_another_file() {
        let tmpdir = tempdir().unwrap();
        let link = tmpdir.path().join("link");
        let original = tmpdir.path().join("original");
        let other_target = tmpdir.path().join("other-target");
        symlink_file(&other_target, &link).unwrap();

        let res = ensure_symlink_file(&original, &link);

        assert!(res.is_err_and(|err| err.kind() == ErrorKind::AlreadyExists));
    }
}
