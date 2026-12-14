use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

type Rewrite = (PathBuf, String, String);

fn unchanged(path: &Path, original: &str) -> io::Result<fs::Permissions> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() || meta.permissions().readonly() {
        return Err(io::Error::other(
            "refusing to replace a link, non-file or read-only file",
        ));
    }
    #[cfg(unix)]
    if std::os::unix::fs::MetadataExt::nlink(&meta) != 1 {
        return Err(io::Error::other("refusing to break hard links"));
    }
    if fs::read(path)? != original.as_bytes() {
        return Err(io::Error::other(
            "file changed during rewrite; retry with the current contents",
        ));
    }
    Ok(meta.permissions())
}

pub(super) fn commit(files: &[Rewrite]) -> Result<(), String> {
    replace(
        files,
        |file, text| file.write_all(text.as_bytes()),
        |temp, path| temp.persist(path).map(|_| ()).map_err(|error| error.error),
    )
}

fn replace(
    files: &[Rewrite],
    mut write: impl FnMut(&mut fs::File, &str) -> io::Result<()>,
    mut persist: impl FnMut(NamedTempFile, &Path) -> io::Result<()>,
) -> Result<(), String> {
    let paths = |entries: &[Rewrite]| {
        entries
            .iter()
            .map(|entry| entry.0.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let failure = |path: &Path, error: io::Error, done: usize| {
        format!(
            "{}: {error}; completed: [{}]; not updated: [{}]",
            path.display(),
            paths(&files[..done]),
            paths(&files[done..])
        )
    };
    let mut staged = Vec::with_capacity(files.len());
    for (path, original, result) in files {
        let mut prepare = || -> io::Result<NamedTempFile> {
            let permissions = unchanged(path, original)?;
            let mut temp = NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
            write(temp.as_file_mut(), result)?;
            temp.as_file().set_permissions(permissions)?;
            temp.as_file().sync_all()?;
            Ok(temp)
        };
        staged.push(prepare().map_err(|error| failure(path, error, 0))?);
    }
    for (done, ((path, original, _), temp)) in files.iter().zip(staged).enumerate() {
        unchanged(path, original)
            .and_then(|permissions| {
                if permissions != temp.as_file().metadata()?.permissions() {
                    return Err(io::Error::other("file permissions changed during rewrite"));
                }
                persist(temp, path)
            })
            .map_err(|error| failure(path, error, done))?;
        eprintln!("updated {}", path.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_stage_or_concurrent_change_preserves_original_and_cleans_temps() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("view.rs");
        fs::write(&path, "old").unwrap();
        let files = [(path.clone(), "old".into(), "new".into())];
        assert!(
            replace(
                &files,
                |_, _| Err(io::Error::other("disk full")),
                |_, _| unreachable!()
            )
            .is_err()
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");
        let error = replace(
            &files,
            |_, _| fs::write(&path, "editor"),
            |_, _| unreachable!(),
        )
        .unwrap_err();
        assert!(error.contains("changed during rewrite"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "editor");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn replace_failure_reports_partial_progress_and_preserves_permissions() {
        let dir = tempfile::tempdir().unwrap();
        let files = ["one.rs", "two.rs"].map(|name| {
            let path = dir.path().join(name);
            fs::write(&path, "old").unwrap();
            #[cfg(unix)]
            fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o750))
                .unwrap();
            (path, "old".into(), "new".into())
        });
        let permissions = fs::metadata(&files[0].0).unwrap().permissions();
        let error = replace(
            &files,
            |file, text| file.write_all(text.as_bytes()),
            |temp, path| {
                if path == files[1].0 {
                    return Err(io::Error::other("replace failed"));
                }
                temp.persist(path)?;
                Ok(())
            },
        )
        .unwrap_err();
        assert!(error.contains("one.rs]; not updated:") && error.ends_with("two.rs]"));
        assert_eq!(fs::read_to_string(&files[0].0).unwrap(), "new");
        assert_eq!(
            fs::metadata(&files[0].0).unwrap().permissions(),
            permissions
        );
        assert_eq!(fs::read_to_string(&files[1].0).unwrap(), "old");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }
}
