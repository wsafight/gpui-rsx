//! Process-local cache for `cargo metadata` invocations to avoid redundant subprocess calls
//! across workspace file discovery, feature scale resolution, doctor, and dev preflight.
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct CacheKey {
    manifest: Option<PathBuf>,
    no_deps: bool,
    offline: bool,
    features: Option<String>,
}

type CacheMap = HashMap<CacheKey, Value>;

fn cache() -> &'static Mutex<CacheMap> {
    static CACHE: OnceLock<Mutex<CacheMap>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn clear_cache(cache: &Mutex<CacheMap>) {
    cache.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// Clears all cached `cargo metadata` results (e.g. when `Cargo.toml` changes in LSP).
pub(crate) fn clear() {
    clear_cache(cache());
}

/// Runs `cargo metadata --format-version 1` with process-local caching.
/// When `no_deps == true`, an existing full (`no_deps == false`) entry for the same
/// manifest/offline/features is reused without spawning a second `cargo` process.
pub(crate) fn query(
    manifest: Option<&Path>,
    no_deps: bool,
    offline: bool,
    features: Option<&str>,
) -> Result<Value, String> {
    query_in(cache(), manifest, no_deps, offline, features)
}

fn query_in(
    cache: &Mutex<CacheMap>,
    manifest: Option<&Path>,
    no_deps: bool,
    offline: bool,
    features: Option<&str>,
) -> Result<Value, String> {
    let canonical_manifest =
        manifest.map(|p| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_owned()));
    let key = CacheKey {
        manifest: canonical_manifest,
        no_deps,
        offline,
        features: features.map(str::to_owned),
    };
    {
        let guard = cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(hit) = guard.get(&key) {
            return Ok(hit.clone());
        }
        // Full metadata is a strict superset of `--no-deps` metadata.
        if no_deps {
            let full_key = CacheKey {
                no_deps: false,
                ..key.clone()
            };
            if let Some(hit) = guard.get(&full_key) {
                return Ok(hit.clone());
            }
        }
    }

    let mut cmd = Command::new("cargo");
    cmd.args(["metadata", "--format-version", "1"]);
    if no_deps {
        cmd.arg("--no-deps");
    }
    if offline {
        cmd.arg("--offline");
    }
    if let Some(features) = features {
        cmd.args(["--features", features]);
    }
    if let Some(path) = manifest {
        cmd.arg("--manifest-path").arg(path);
    }
    let result = cmd
        .output()
        .map_err(|e| format!("cannot run cargo metadata: {e}"))?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).into_owned());
    }
    let value: Value = serde_json::from_slice(&result.stdout).map_err(|e| e.to_string())?;
    cache
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(key, value.clone());
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    fn local_cache() -> Mutex<CacheMap> {
        Mutex::new(HashMap::new())
    }

    fn key(manifest: &Path, no_deps: bool, offline: bool, features: Option<&str>) -> CacheKey {
        CacheKey {
            manifest: Some(manifest.to_path_buf()),
            no_deps,
            offline,
            features: features.map(str::to_owned),
        }
    }

    #[test]
    fn no_deps_query_reuses_full_metadata_entry() {
        let cache = local_cache();
        let manifest = PathBuf::from("/tmp/fake-manifest-cache-test/Cargo.toml");
        let payload = serde_json::json!({ "packages": [], "resolve": { "nodes": [] } });
        cache
            .lock()
            .unwrap()
            .insert(key(&manifest, false, true, None), payload.clone());

        let reused = query_in(&cache, Some(&manifest), true, true, None).unwrap();
        assert_eq!(reused, payload);
    }

    #[test]
    fn full_query_does_not_reuse_no_deps_entry() {
        let cache = local_cache();
        let dir = tempfile::tempdir().unwrap();
        let manifest = dir.path().join("Cargo.toml");
        let payload = serde_json::json!({ "packages": [{ "name": "fake" }] });
        cache
            .lock()
            .unwrap()
            .insert(key(&manifest, true, true, None), payload.clone());

        // A full query must not treat the lighter `--no-deps` payload as complete metadata.
        assert!(query_in(&cache, Some(&manifest), false, true, None).is_err());
        assert!(
            cache
                .lock()
                .unwrap()
                .get(&key(&manifest, false, true, None))
                .is_none()
        );
        // The original `--no-deps` entry is still reusable.
        assert_eq!(
            query_in(&cache, Some(&manifest), true, true, None).unwrap(),
            payload
        );
    }

    #[test]
    fn cache_key_distinguishes_offline_features_and_no_deps() {
        let cache = local_cache();
        let dir = tempfile::tempdir().unwrap();
        let manifest = dir.path().join("Cargo.toml");
        let payload = serde_json::json!({ "marker": "cached" });

        cache
            .lock()
            .unwrap()
            .insert(key(&manifest, false, false, None), payload.clone());
        // Different offline flag misses and attempts a real cargo invocation.
        assert!(query_in(&cache, Some(&manifest), false, true, None).is_err());
        assert_eq!(
            query_in(&cache, Some(&manifest), false, false, None).unwrap(),
            payload
        );

        cache
            .lock()
            .unwrap()
            .insert(key(&manifest, false, true, Some("alpha")), payload.clone());
        // Different features and no features both miss.
        assert!(
            query_in(&cache, Some(&manifest), false, true, Some("beta"))
                .unwrap_err()
                .len()
                > 0
        );
        assert!(query_in(&cache, Some(&manifest), false, true, None).is_err());
        assert_eq!(
            query_in(&cache, Some(&manifest), false, true, Some("alpha")).unwrap(),
            payload
        );
    }

    #[test]
    fn clear_removes_all_cached_entries() {
        let cache = local_cache();
        let dir = tempfile::tempdir().unwrap();
        let manifest = dir.path().join("Cargo.toml");
        cache
            .lock()
            .unwrap()
            .insert(key(&manifest, false, true, None), serde_json::json!({}));
        assert!(!cache.lock().unwrap().is_empty());
        clear_cache(&cache);
        assert!(cache.lock().unwrap().is_empty());
    }

    #[test]
    fn manifest_paths_are_canonicalized_before_cache_lookup() {
        let cache = local_cache();
        let dir = tempfile::tempdir().unwrap();
        let manifest = dir.path().join("Cargo.toml");
        std::fs::write(&manifest, "").unwrap();
        let canonical = std::fs::canonicalize(&manifest).unwrap();
        let payload = serde_json::json!({ "canonical": true });
        cache
            .lock()
            .unwrap()
            .insert(key(&canonical, false, true, None), payload.clone());

        // The uncanonicalized path still hits the canonical cache entry.
        assert_eq!(
            query_in(&cache, Some(&manifest), false, true, None).unwrap(),
            payload
        );
    }

    #[test]
    fn real_metadata_is_cached_and_errors_are_not_cached() {
        let cache = local_cache();
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/lib.rs"), "").unwrap();
        let manifest = dir.path().join("Cargo.toml");
        std::fs::write(
            &manifest,
            "[package]\nname = \"cache-probe\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        )
        .unwrap();

        let first = query_in(&cache, Some(&manifest), true, true, None).unwrap();
        assert_eq!(first["packages"][0]["name"], "cache-probe");

        // The cached value is served even after the manifest becomes invalid.
        std::fs::write(&manifest, "this is not valid toml [[[").unwrap();
        assert_eq!(
            query_in(&cache, Some(&manifest), true, true, None).unwrap(),
            first
        );

        // Failures are never cached.
        let missing = dir.path().join("missing/Cargo.toml");
        let error = query_in(&cache, Some(&missing), true, true, None).unwrap_err();
        assert!(!error.is_empty());
        assert!(
            cache
                .lock()
                .unwrap()
                .get(&key(&missing, true, true, None))
                .is_none()
        );
    }

    #[test]
    fn feature_flags_are_forwarded_to_cargo_metadata() {
        let cache = local_cache();
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/lib.rs"), "").unwrap();
        let manifest = dir.path().join("Cargo.toml");
        std::fs::write(
            &manifest,
            "[package]\nname = \"feature-probe\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\
             [features]\nextra = []\n",
        )
        .unwrap();

        let metadata = query_in(&cache, Some(&manifest), false, true, Some("extra")).unwrap();
        assert_eq!(metadata["packages"][0]["name"], "feature-probe");
        assert!(
            query_in(&cache, Some(&manifest), false, true, Some("does-not-exist")).is_err(),
            "unknown feature should fail the metadata query"
        );
    }

    #[test]
    fn public_query_and_clear_delegate_to_process_cache() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/lib.rs"), "").unwrap();
        let manifest = dir.path().join("Cargo.toml");
        std::fs::write(
            &manifest,
            "[package]\nname = \"public-query-probe\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        )
        .unwrap();

        let first = query(Some(&manifest), true, true, None).unwrap();
        assert_eq!(first["packages"][0]["name"], "public-query-probe");
        let second = query(Some(&manifest), true, true, None).unwrap();
        assert_eq!(first, second);
        clear();
    }
}
