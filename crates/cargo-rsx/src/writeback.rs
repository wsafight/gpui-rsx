use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

type Rewrite = (PathBuf, String, String);

/// Lightweight content fingerprint (length + 64-bit FNV-1a) so streamed staging does not
/// keep full original file contents in memory across large workspaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fingerprint {
    len: usize,
    hash: u64,
}

impl Fingerprint {
    fn of(bytes: &[u8]) -> Self {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for &b in bytes {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        Self {
            len: bytes.len(),
            hash,
        }
    }
}

fn check_file_meta(path: &Path) -> io::Result<fs::Permissions> {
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
    Ok(meta.permissions())
}

fn unchanged(path: &Path, original: &str) -> io::Result<fs::Permissions> {
    let permissions = check_file_meta(path)?;
    if fs::read(path)? != original.as_bytes() {
        return Err(io::Error::other(
            "file changed during rewrite; retry with the current contents",
        ));
    }
    Ok(permissions)
}

fn unchanged_fingerprint(path: &Path, expected: Fingerprint) -> io::Result<fs::Permissions> {
    let permissions = check_file_meta(path)?;
    let disk = fs::read(path)?;
    if Fingerprint::of(&disk) != expected {
        return Err(io::Error::other(
            "file changed during rewrite; retry with the current contents",
        ));
    }
    Ok(permissions)
}

/// Streams rewritten files straight into sibling temp files so large workspace `fmt --write`
/// and `migrate --write` runs do not hold every original and rewritten file in RAM at once.
/// Dropping an uncommitted batch automatically removes all staged temp files.
#[derive(Default)]
pub(super) struct StagedBatch {
    entries: Vec<(PathBuf, Fingerprint, NamedTempFile)>,
}

impl StagedBatch {
    pub(super) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub(super) fn stage(
        &mut self,
        path: PathBuf,
        original: &str,
        result: &str,
    ) -> Result<(), String> {
        let expected = Fingerprint::of(original.as_bytes());
        let prepare = || -> io::Result<NamedTempFile> {
            let permissions = unchanged_fingerprint(&path, expected)?;
            let mut temp = NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
            temp.as_file_mut().write_all(result.as_bytes())?;
            temp.as_file().set_permissions(permissions)?;
            temp.as_file().sync_all()?;
            Ok(temp)
        };
        let temp = prepare().map_err(|error| {
            format!(
                "{}: {error}; completed: []; not updated: [{}]",
                path.display(),
                path.display()
            )
        })?;
        self.entries.push((path, expected, temp));
        Ok(())
    }

    pub(super) fn commit(self) -> Result<(), String> {
        let all_paths: Vec<String> = self
            .entries
            .iter()
            .map(|(p, _, _)| p.display().to_string())
            .collect();
        for (done, (path, expected, temp)) in self.entries.into_iter().enumerate() {
            unchanged_fingerprint(&path, expected)
                .and_then(|permissions| {
                    if permissions != temp.as_file().metadata()?.permissions() {
                        return Err(io::Error::other("file permissions changed during rewrite"));
                    }
                    temp.persist(&path).map(|_| ()).map_err(|error| error.error)
                })
                .map_err(|error| {
                    format!(
                        "{}: {error}; completed: [{}]; not updated: [{}]",
                        path.display(),
                        all_paths[..done].join(", "),
                        all_paths[done..].join(", ")
                    )
                })?;
            eprintln!("updated {}", path.display());
        }
        Ok(())
    }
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

    #[test]
    fn fingerprint_distinguishes_length_and_content() {
        let baseline = Fingerprint::of(b"abc");
        assert_eq!(baseline, Fingerprint::of(b"abc"));
        assert_ne!(baseline, Fingerprint::of(b"abd"));
        assert_ne!(baseline, Fingerprint::of(b"abcd"));
        assert_eq!(baseline.len, 3);
        assert_eq!(Fingerprint::of(b"").len, 0);
    }

    #[test]
    fn empty_staged_batch_commits_as_a_noop() {
        let batch = StagedBatch::default();
        assert!(batch.is_empty());
        batch.commit().unwrap();
    }

    #[test]
    fn staged_batch_commits_multiple_files_and_preserves_permissions() {
        let dir = tempfile::tempdir().unwrap();
        let first = dir.path().join("one.rs");
        let second = dir.path().join("two.rs");
        fs::write(&first, "old one").unwrap();
        fs::write(&second, "old two").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&first, fs::Permissions::from_mode(0o750)).unwrap();
            fs::set_permissions(&second, fs::Permissions::from_mode(0o640)).unwrap();
        }
        let first_permissions = fs::metadata(&first).unwrap().permissions();
        let second_permissions = fs::metadata(&second).unwrap().permissions();

        let mut batch = StagedBatch::default();
        batch.stage(first.clone(), "old one", "new one").unwrap();
        batch.stage(second.clone(), "old two", "new two").unwrap();
        assert!(!batch.is_empty());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 4);

        batch.commit().unwrap();
        assert_eq!(fs::read_to_string(&first).unwrap(), "new one");
        assert_eq!(fs::read_to_string(&second).unwrap(), "new two");
        assert_eq!(
            fs::metadata(&first).unwrap().permissions(),
            first_permissions
        );
        assert_eq!(
            fs::metadata(&second).unwrap().permissions(),
            second_permissions
        );
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[test]
    fn dropping_uncommitted_batch_cleans_staged_temp_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("view.rs");
        fs::write(&path, "old").unwrap();

        let mut batch = StagedBatch::default();
        batch.stage(path.clone(), "old", "new").unwrap();
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");

        drop(batch);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");
    }

    #[test]
    fn stage_rejects_file_changed_since_it_was_read() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("view.rs");
        fs::write(&path, "editor").unwrap();

        let mut batch = StagedBatch::default();
        let error = batch.stage(path.clone(), "old", "new").unwrap_err();
        assert!(error.contains("changed during rewrite"), "{error}");
        assert!(error.contains("completed: []"), "{error}");
        assert!(batch.is_empty());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
        assert_eq!(fs::read_to_string(&path).unwrap(), "editor");
    }

    #[test]
    fn failure_on_later_file_leaves_earlier_file_untouched_and_cleans_temps() {
        let dir = tempfile::tempdir().unwrap();
        let first = dir.path().join("one.rs");
        let second = dir.path().join("two.rs");
        fs::write(&first, "old").unwrap();
        fs::write(&second, "editor").unwrap();

        let mut batch = StagedBatch::default();
        batch.stage(first.clone(), "old", "new").unwrap();
        let error = batch.stage(second.clone(), "old", "new").unwrap_err();
        assert!(error.contains("changed during rewrite"), "{error}");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 3);

        drop(batch);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
        assert_eq!(fs::read_to_string(&first).unwrap(), "old");
        assert_eq!(fs::read_to_string(&second).unwrap(), "editor");
    }

    #[test]
    fn commit_detects_concurrent_modification_and_reports_progress() {
        let dir = tempfile::tempdir().unwrap();
        let first = dir.path().join("one.rs");
        let second = dir.path().join("two.rs");
        fs::write(&first, "old one").unwrap();
        fs::write(&second, "old two").unwrap();

        let mut batch = StagedBatch::default();
        batch.stage(first.clone(), "old one", "new one").unwrap();
        batch.stage(second.clone(), "old two", "new two").unwrap();
        fs::write(&second, "editor").unwrap();

        let error = batch.commit().unwrap_err();
        assert!(error.contains("changed during rewrite"), "{error}");
        assert!(
            error.contains(&format!("completed: [{}]", first.display())),
            "{error}"
        );
        assert!(
            error.contains(&format!("not updated: [{}]", second.display())),
            "{error}"
        );
        assert_eq!(fs::read_to_string(&first).unwrap(), "new one");
        assert_eq!(fs::read_to_string(&second).unwrap(), "editor");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn commit_detects_permission_change_after_staging() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("view.rs");
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();

        let mut batch = StagedBatch::default();
        batch.stage(path.clone(), "old", "new").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();

        let error = batch.commit().unwrap_err();
        assert!(
            error.contains("permissions changed during rewrite"),
            "{error}"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn stage_refuses_read_only_symlink_and_hard_link_targets() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let dir = tempfile::tempdir().unwrap();
        let mut batch = StagedBatch::default();

        let readonly = dir.path().join("readonly.rs");
        fs::write(&readonly, "old").unwrap();
        fs::set_permissions(&readonly, fs::Permissions::from_mode(0o444)).unwrap();
        let error = batch.stage(readonly.clone(), "old", "new").unwrap_err();
        assert!(error.contains("read-only"), "{error}");
        assert!(batch.is_empty());
        fs::set_permissions(&readonly, fs::Permissions::from_mode(0o644)).unwrap();

        let target = dir.path().join("target.rs");
        fs::write(&target, "old").unwrap();
        let link = dir.path().join("link.rs");
        symlink(&target, &link).unwrap();
        let error = batch.stage(link.clone(), "old", "new").unwrap_err();
        assert!(error.contains("refusing to replace a link"), "{error}");
        assert_eq!(fs::read_to_string(&target).unwrap(), "old");

        let hard = dir.path().join("hard.rs");
        let hard_link = dir.path().join("hard-link.rs");
        fs::write(&hard, "old").unwrap();
        fs::hard_link(&hard, &hard_link).unwrap();
        let error = batch.stage(hard.clone(), "old", "new").unwrap_err();
        assert!(error.contains("refusing to break hard links"), "{error}");
        assert_eq!(fs::read_to_string(&hard).unwrap(), "old");
        assert!(batch.is_empty());
    }

    #[test]
    fn stage_rejects_directories_and_missing_paths() {
        let dir = tempfile::tempdir().unwrap();
        let subdir = dir.path().join("sub");
        fs::create_dir(&subdir).unwrap();
        let mut batch = StagedBatch::default();

        let error = batch.stage(subdir.clone(), "", "new").unwrap_err();
        assert!(error.contains("refusing to replace"), "{error}");
        let error = batch
            .stage(dir.path().join("missing.rs"), "", "new")
            .unwrap_err();
        assert!(!error.is_empty());
        assert!(batch.is_empty());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
