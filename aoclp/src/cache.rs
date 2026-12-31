//! Naive disk-based cache implementation used by [`Input`] to cache puzzle data locally.
//!
//! See [`DiskCache`].
//!
//! [`Input`]: crate::aoc::Input

use std::error::Error;
use std::fmt::Debug;
use std::fs::{DirEntry, create_dir_all, read_dir, read_to_string, remove_file, rename, write};
use std::path::{Path, PathBuf, absolute};
use std::str::FromStr;

use anyhow::anyhow;

use crate::anyhow::Context;

/// A key/value map that stores data on disk.
///
/// Used by [`Input`] to cache puzzle data.
///
/// [`Input`]: crate::aoc::Input
#[derive(Debug)]
pub struct DiskCache {
    path: PathBuf,
}

const CACHE_FILE_EXT: &str = "txt";
const CACHE_FILE_TMP_EXT: &str = "txt.tmp";
const CACHE_FILE_PC_EXT: &str = "txt.pc";

impl DiskCache {
    /// Creates a new disk cache storing data in the given directory.
    ///
    /// The cache directory will be created if it doesn't exist already.
    pub fn new<P>(path: P) -> crate::Result<Self>
    where
        P: AsRef<Path>,
    {
        let path = absolute(path).with_context(|| "failed to get absolute cache path")?;
        create_dir_all(&path).with_context(|| "failed to create cache directory")?;

        let cache = Self { path };
        cache.commit_all()?;
        cache.cleanup_all()?;

        Ok(cache)
    }

    /// Returns the value stored in the cache for the given key.
    ///
    /// The key is used as file name to store the data, so must be a legal file name.
    ///
    /// ## Return value
    ///
    /// | When...                   | Return value     |
    /// |---------------------------|------------------|
    /// | Key is in the cache       | `Ok(Some(data))` |
    /// | Key is not in the cache   | `Ok(None)`       |
    /// | Error occurs loading data | `Err(error)`     |
    pub fn get<K, V>(&self, key: K) -> crate::Result<Option<V>>
    where
        K: AsRef<str>,
        V: FromStr,
        <V as FromStr>::Err: Error + Send + Sync + 'static,
    {
        let key = key.as_ref();

        let file_path = self.commit(key)?;
        if !file_path.is_file() {
            return Ok(None);
        }

        Ok(Some(
            read_to_string(file_path)
                .with_context(|| format!("failed to read cache file for key '{key}'"))?
                .parse()
                .with_context(|| format!("failed to parse cache file for key '{key}'"))?,
        ))
    }

    /// Stores a value in the cache, associating it with the given key. Any existing
    /// data associated with that key is overwritten.
    ///
    /// The key is used as file name to store the data, so must be a legal file name.
    pub fn set<K, V>(&self, key: K, value: V) -> crate::Result<()>
    where
        K: AsRef<str>,
        V: TryInto<String>,
        <V as TryInto<String>>::Error: Error + Send + Sync + 'static,
    {
        let key = key.as_ref();
        let data = value
            .try_into()
            .with_context(|| format!("failed to convert cache value for key '{key}' to string"))?;

        let tmp_file_path = self.path_for(key.as_ref(), CACHE_FILE_TMP_EXT);
        write(&tmp_file_path, data).with_context(|| {
            format!("failed to write cache file for key '{key}' to '{}'", tmp_file_path.display(),)
        })?;

        self.precommit(key)?;
        let _ = self.commit(key)?;

        Ok(())
    }

    fn path_for(&self, key: &str, ext: &str) -> PathBuf {
        self.path.join(key).with_added_extension(ext)
    }

    fn keys(
        &self,
        ext: &str,
    ) -> crate::Result<impl Iterator<Item = crate::Result<(String, DirEntry)>> + Debug> {
        Ok(read_dir(&self.path)
            .with_context(|| "failed to iterate cache keys")?
            .filter_map(|res| match res.map(|e| (Self::key_from_file(e.path(), ext), e)) {
                Ok((Some(key), e)) => Some(Ok((key, e))),
                Ok((None, _)) => None,
                Err(_) => Some(Err(anyhow!("failed to iterate cache keys"))),
            }))
    }

    fn precommit(&self, key: &str) -> crate::Result<()> {
        let tmp_file_path = self.path_for(key.as_ref(), CACHE_FILE_TMP_EXT);
        let pc_file_path = self.path_for(key.as_ref(), CACHE_FILE_PC_EXT);
        rename(&tmp_file_path, &pc_file_path).with_context(|| {
            format!(
                "failed to rename temp cache file for key '{key}' from '{}' to '{}",
                tmp_file_path.display(),
                pc_file_path.display(),
            )
        })?;

        Ok(())
    }

    fn commit(&self, key: &str) -> crate::Result<PathBuf> {
        let file_path = self.path_for(key.as_ref(), CACHE_FILE_EXT);
        let pc_file_path = self.path_for(key.as_ref(), CACHE_FILE_PC_EXT);
        if pc_file_path.is_file() {
            rename(&pc_file_path, &file_path).with_context(|| {
                format!(
                    "failed to rename pre-commit cache file for key '{key}' from '{}' to '{}",
                    pc_file_path.display(),
                    file_path.display(),
                )
            })?;
        }

        Ok(file_path)
    }

    fn commit_all(&self) -> crate::Result<()> {
        for key in self.keys(CACHE_FILE_PC_EXT)? {
            let (key, _) = key?;
            let _ = self.commit(&key)?;
        }

        Ok(())
    }

    fn cleanup(&self, key: &str) -> crate::Result<()> {
        let tmp_file_path = self.path_for(key.as_ref(), CACHE_FILE_TMP_EXT);
        if tmp_file_path.is_file() {
            remove_file(&tmp_file_path).with_context(|| {
                format!(
                    "failed to delete leftover temp cache file for key '{key}' at '{}'",
                    tmp_file_path.display(),
                )
            })?;
        }

        Ok(())
    }

    fn cleanup_all(&self) -> crate::Result<()> {
        for key in self.keys(CACHE_FILE_TMP_EXT)? {
            let (key, _) = key?;
            self.cleanup(&key)?;
        }

        Ok(())
    }

    fn key_from_file<P>(path: P, ext: &str) -> Option<String>
    where
        P: AsRef<Path>,
    {
        let path = path.as_ref();
        if !path.is_file() {
            return None;
        }

        path.file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_suffix(ext))
            .and_then(|name| name.strip_suffix("."))
            .map(<_>::into)
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use std::io;

    use assert_matches::assert_matches;
    use rstest::rstest;
    use tempfile::{TempDir, tempdir};

    use super::*;

    #[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error)]
    enum TestError {
        #[error("test error")]
        Test,
    }

    fn temp_cache() -> (TempDir, DiskCache) {
        let temp_dir = tempdir().expect("failed to create temp cache directory");
        let disk_cache = DiskCache::new(temp_dir.path()).expect("failed to create temp disk cache");
        (temp_dir, disk_cache)
    }

    mod get {
        use super::*;

        const KEY: &str = "k";

        #[test]
        fn existing() {
            let (_temp_dir, cache) = temp_cache();
            write(cache.path_for(KEY, CACHE_FILE_EXT), KEY).unwrap();

            let value = cache.get::<_, String>(KEY);
            assert_matches!(value, Ok(Some(v)) if v == KEY);
        }

        #[test]
        fn absent() {
            let (_temp_dir, cache) = temp_cache();

            let value = cache.get::<_, String>(KEY);
            assert_matches!(value, Ok(None));
        }

        mod errors {
            use super::*;

            #[test]
            fn parse() {
                let (_temp_dir, cache) = temp_cache();
                write(cache.path_for(KEY, CACHE_FILE_EXT), KEY).unwrap();

                let value = cache.get::<_, i64>(KEY);
                assert!(value.is_err());
            }
        }
    }

    mod set {
        use super::*;

        const KEY: &str = "k";

        #[test]
        fn new_value() {
            let (_temp_dir, cache) = temp_cache();

            assert!(cache.set(KEY, "one").is_ok());
            let actual = cache.get::<_, String>(KEY);
            assert_matches!(actual, Ok(Some(v)) if v == "one");
        }

        #[test]
        fn overwritten_value() {
            let (_temp_dir, cache) = temp_cache();

            assert!(cache.set(KEY, "one").is_ok());
            assert!(cache.set(KEY, "two").is_ok());
            let actual = cache.get::<_, String>(KEY);
            assert_matches!(actual, Ok(Some(v)) if v == "two");
        }

        mod errors {
            use super::*;

            #[derive(Debug, Copy, Clone)]
            struct Unconvertible;

            impl TryFrom<Unconvertible> for String {
                type Error = TestError;

                fn try_from(_value: Unconvertible) -> Result<Self, Self::Error> {
                    Err(Self::Error::Test)
                }
            }

            #[test]
            fn conversion() {
                let (_temp_dir, cache) = temp_cache();

                let res = cache.set(KEY, Unconvertible);
                assert_matches!(res, Err(err) => {
                    assert_matches!(err.downcast_ref::<TestError>(), Some(TestError::Test));
                });
            }

            #[test]
            fn write() {
                let (temp_dir, cache) = temp_cache();
                drop(temp_dir);

                let res = cache.set(KEY, "one");
                assert_matches!(res, Err(err) => {
                    assert_matches!(err.downcast_ref::<io::Error>(), Some(err) => {
                        assert_eq!(io::ErrorKind::NotFound, err.kind());
                    });
                });
            }
        }
    }

    mod keys {
        use super::*;

        const TMP_KEY: &str = "tmp";
        const PC_KEY: &str = "pc";
        const COMMITTED_KEY: &str = "committed";
        const NON_KEY: &str = "non";

        fn temp_cache_with_files() -> (TempDir, DiskCache) {
            let (temp_dir, cache) = temp_cache();

            write(cache.path_for(TMP_KEY, CACHE_FILE_TMP_EXT), TMP_KEY).unwrap();
            write(cache.path_for(PC_KEY, CACHE_FILE_PC_EXT), PC_KEY).unwrap();
            write(cache.path_for(COMMITTED_KEY, CACHE_FILE_EXT), COMMITTED_KEY).unwrap();
            write(cache.path_for(NON_KEY, "aoclp"), NON_KEY).unwrap();

            (temp_dir, cache)
        }

        fn keys_vec(cache: &DiskCache, ext: &str) -> Vec<(String, DirEntry)> {
            cache.keys(ext).unwrap().collect::<Result<_, _>>().unwrap()
        }

        #[rstest]
        #[case::temp_files_ext(CACHE_FILE_TMP_EXT, TMP_KEY)]
        #[case::precommitted_files_ext(CACHE_FILE_PC_EXT, PC_KEY)]
        #[case::committed_files_ext(CACHE_FILE_EXT, COMMITTED_KEY)]
        fn with(#[case] ext: &str, #[case] expected_key: &str) {
            let (_temp_dir, cache) = temp_cache_with_files();

            let keys = keys_vec(&cache, ext);
            assert_eq!(1, keys.len());

            let (actual_key, _) = &keys[0];
            assert_eq!(expected_key, actual_key);
        }

        mod errors {
            use super::*;

            #[test]
            fn cache_directory_disappears_before_iteration() {
                let (temp_dir, cache) = temp_cache();
                drop(temp_dir);

                let keys = cache.keys(CACHE_FILE_EXT);
                assert_matches!(keys, Err(err) => {
                    assert_matches!(err.downcast_ref::<io::Error>(), Some(err) => {
                        assert_eq!(io::ErrorKind::NotFound, err.kind());
                    });
                });
            }
        }
    }

    mod recovery {
        use super::*;

        const TMP_KEY: &str = "tmp";
        const PC_KEY: &str = "pc";
        const COMMITTED_KEY: &str = "committed";
        const NON_KEY: &str = "non";

        #[test]
        fn initial() {
            let temp_dir = tempdir().unwrap();

            let write = |key, ext| {
                write(temp_dir.path().join(key).with_extension(ext), key).unwrap();
            };

            write(TMP_KEY, CACHE_FILE_TMP_EXT);
            write(PC_KEY, CACHE_FILE_PC_EXT);
            write(COMMITTED_KEY, CACHE_FILE_EXT);
            write(NON_KEY, "aoclp");

            let cache = DiskCache::new(temp_dir.path());
            assert!(cache.is_ok());

            let key_exists = |key, ext| temp_dir.path().join(key).with_extension(ext).is_file();

            assert!(!key_exists(TMP_KEY, CACHE_FILE_TMP_EXT));
            assert!(!key_exists(PC_KEY, CACHE_FILE_PC_EXT));
            assert!(key_exists(PC_KEY, CACHE_FILE_EXT));
            assert!(key_exists(COMMITTED_KEY, CACHE_FILE_EXT));
            assert!(key_exists(NON_KEY, "aoclp"));
        }
    }
}
