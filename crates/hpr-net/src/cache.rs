//! The on-disk cache: one file per URL, its answer and what the cache knows about it together.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use crate::NetError;

/// A directory of cached responses, keyed by URL.
///
/// Each URL is stored as one file, `<key>.answer`, where `<key>` is the 64-bit FNV-1a hash of the
/// URL in hex. Its first line is JSON: the URL, when it was fetched, the body's length, and an
/// FNV-1a hash of all three with the body. The body follows as it came. The URL is there so that two
/// URLs whose hashes collide read as a miss rather than as each other's data; the length and the
/// hash, so that a file cut short or damaged reads as [`NetError::CorruptEntry`], never as an answer
/// or under another date. The hash is no signature: anyone who can write the folder can forge one.
///
/// A file is written whole under a temporary name, sent to the disk and renamed over the one
/// before. So a program or a computer that stops in the middle of a write leaves the copy before,
/// whole. Nothing locks the cache, and nothing needs to: of two programs that save one URL at once,
/// the last leaves its own answer whole.
///
/// Release 0.2 and earlier stored a URL as two files, `<key>.bin` (the bytes) and `<key>.json` (the
/// URL and the time). Those still read, so a cache filled before an update answers after it. Where
/// a URL has both, the one fetched later answers. A save takes away two files dated after it: only a
/// wrong clock dates a copy so.
#[derive(Debug, Clone)]
pub struct Cache {
    dir: PathBuf,
}

/// The first line of a `<key>.answer` file.
#[derive(Debug, Serialize, Deserialize)]
struct Head {
    url: String,
    fetched_at_s: u64,
    bytes: usize,
    /// [`Head::hash`], in hex.
    fnv1a64: String,
}

impl Head {
    /// The first line for `body`, `url`'s answer fetched at `fetched_at_s`.
    fn of(url: &str, fetched_at_s: u64, body: &[u8]) -> Self {
        Self {
            url: url.to_owned(),
            fetched_at_s,
            bytes: body.len(),
            fnv1a64: format!("{:016x}", Self::hash(url, fetched_at_s, body)),
        }
    }

    /// The hash of the URL, the time and the body, each on a line of its own.
    fn hash(url: &str, fetched_at_s: u64, body: &[u8]) -> u64 {
        let named = fnv1a64(format!("{url}\n{fetched_at_s}\n").as_bytes());
        fnv1a64_on(named, body)
    }
}

/// What the cache knows about one URL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheEntry {
    /// The URL the bytes came from.
    pub url: String,
    /// When they were fetched, in seconds since the Unix epoch.
    pub fetched_at_s: u64,
    /// The response body.
    #[serde(skip)]
    pub body: Vec<u8>,
}

impl Cache {
    /// A cache in `dir`, created on the first write.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// The directory the cache lives in.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The standard place for HPR Sim's cache on this platform, or `None` if the environment names no
    /// home folder.
    ///
    /// `HPR_CACHE_DIR`, when set and not empty, wins on every platform; it is used as given, so a
    /// relative path is taken from the current directory. Otherwise:
    ///
    /// | platform | folder |
    /// |---|---|
    /// | macOS | `$HOME/Library/Caches/co.fusionspace.hpr` |
    /// | Windows | `%LOCALAPPDATA%\FusionSpace\hpr\cache` |
    /// | Linux and other Unix | `$XDG_CACHE_HOME/fusionspace-hpr`, or `$HOME/.cache/fusionspace-hpr` |
    ///
    /// `XDG_CACHE_HOME` counts only when it is an absolute path, as the XDG Base Directory
    /// Specification says. The folder is not created until the first write. The names are
    /// FusionSpace HPR's ([ADR-199][adr-199] §4); the `hpr-sim` folders earlier builds used are
    /// not read, so a cache from before the rename refills from the network.
    ///
    /// [adr-199]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0199-the-2026-10-07-fusionspace-hpr.md
    pub fn platform_dir() -> Option<PathBuf> {
        platform_dir_from(std::env::consts::OS, |name| std::env::var_os(name))
    }

    /// `url`'s file with `extension`: `answer`, or release 0.2's `json` and `bin`.
    fn path(&self, url: &str, extension: &str) -> PathBuf {
        let key = fnv1a64(url.as_bytes());
        self.dir.join(format!("{key:016x}.{extension}"))
    }

    /// The cached entry for `url`, or `None` if there is none.
    ///
    /// # Errors
    /// [`NetError::Cache`] if a file exists but cannot be read; [`NetError::CorruptEntry`] if its
    /// first line does not parse, or its body is not the one that was saved. Neither when a copy an
    /// older release saved still reads: that one answers.
    pub fn get(&self, url: &str) -> Result<Option<CacheEntry>, NetError> {
        match (self.get_answer(url), self.get_pair(url)) {
            (Ok(Some(answer)), Ok(Some(pair))) if pair.fetched_at_s > answer.fetched_at_s => {
                Ok(Some(pair))
            }
            (Ok(Some(answer)), _) => Ok(Some(answer)),
            (_, Ok(Some(pair))) => Ok(Some(pair)),
            (Err(error), _) | (Ok(None), Err(error)) => Err(error),
            (Ok(None), Ok(None)) => Ok(None),
        }
    }

    /// The entry in `url`'s `<key>.answer`.
    fn get_answer(&self, url: &str) -> Result<Option<CacheEntry>, NetError> {
        let path = self.path(url, "answer");
        let Some(mut file) = read_optional(&path)? else {
            return Ok(None);
        };
        let corrupt = |reason: String| NetError::CorruptEntry {
            path: path.clone(),
            reason,
        };
        let line = file
            .iter()
            .position(|byte| *byte == b'\n')
            .ok_or_else(|| corrupt("its first line has no end".to_owned()))?;
        let head: Head =
            serde_json::from_slice(&file[..line]).map_err(|error| corrupt(error.to_string()))?;
        if head.url != url {
            // A hash collision: this file holds another URL.
            return Ok(None);
        }
        let body = file.split_off(line + 1);
        if body.len() != head.bytes {
            return Err(corrupt(format!(
                "it holds {} bytes of the {} saved",
                body.len(),
                head.bytes
            )));
        }
        if Head::of(url, head.fetched_at_s, &body).fnv1a64 != head.fnv1a64 {
            return Err(corrupt("its bytes aren't the ones saved".to_owned()));
        }
        Ok(Some(CacheEntry {
            url: head.url,
            fetched_at_s: head.fetched_at_s,
            body,
        }))
    }

    /// The entry in the two files release 0.2 or earlier saved for `url`.
    fn get_pair(&self, url: &str) -> Result<Option<CacheEntry>, NetError> {
        let path = self.path(url, "json");
        let Some(meta) = read_optional(&path)? else {
            return Ok(None);
        };
        let mut entry: CacheEntry =
            serde_json::from_slice(&meta).map_err(|e| NetError::CorruptEntry {
                path,
                reason: e.to_string(),
            })?;
        if entry.url != url {
            // A hash collision: this slot holds another URL.
            return Ok(None);
        }
        let Some(body) = read_optional(&self.path(url, "bin"))? else {
            return Ok(None);
        };
        entry.body = body;
        Ok(Some(entry))
    }

    /// Stores `body` as `url`'s response, fetched at `fetched_at_s`. On an error the copy before, if
    /// there was one, is as it was.
    ///
    /// # Errors
    /// [`NetError::Cache`] if the directory or a file cannot be written.
    pub fn put(&self, url: &str, body: &[u8], fetched_at_s: u64) -> Result<(), NetError> {
        fs::create_dir_all(&self.dir).map_err(|source| NetError::Cache {
            path: self.dir.clone(),
            source,
        })?;
        let path = self.path(url, "answer");
        let mut file = serde_json::to_vec(&Head::of(url, fetched_at_s, body)).map_err(|e| {
            NetError::CorruptEntry {
                path: path.clone(),
                reason: e.to_string(),
            }
        })?;
        file.push(b'\n');
        file.extend_from_slice(body);
        write_atomic(&path, &file)?;
        // What was just fetched is the newest there is. An older release's copy dated after it was
        // saved under a wrong clock, and would answer in its place for as long as that date says.
        if let Ok(Some(pair)) = self.get_pair(url)
            && pair.fetched_at_s > fetched_at_s
        {
            for extension in ["json", "bin"] {
                // Best effort: the answer is saved.
                let _ = fs::remove_file(self.path(url, extension));
            }
        }
        Ok(())
    }
}

/// [`Cache::platform_dir`] for operating system `os` (as [`std::env::consts::OS`] names it), with
/// `var` reading the environment.
fn platform_dir_from(os: &str, var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let set = |name: &str| {
        var(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    if let Some(dir) = set("HPR_CACHE_DIR") {
        return Some(dir);
    }
    match os {
        "macos" => set("HOME").map(|home| {
            home.join("Library")
                .join("Caches")
                .join("co.fusionspace.hpr")
        }),
        "windows" => {
            set("LOCALAPPDATA").map(|local| local.join("FusionSpace").join("hpr").join("cache"))
        }
        _ => set("XDG_CACHE_HOME")
            .filter(|dir| dir.is_absolute())
            .or_else(|| set("HOME").map(|home| home.join(".cache")))
            .map(|cache| cache.join("fusionspace-hpr")),
    }
}

fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, NetError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(NetError::Cache {
            path: path.to_owned(),
            source,
        }),
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), NetError> {
    write_and_flush(path, bytes, File::sync_all)
}

/// Whether `error`, from [`File::sync_all`], says that the file's drive has no such operation, as
/// some network drives answer. Any other means that the bytes may not have reached the disk.
fn no_flush_here(error: &std::io::Error) -> bool {
    // Windows: `ERROR_INVALID_FUNCTION`, `ERROR_NOT_SUPPORTED`. macOS: `ENOTTY`, `ENOTSUP`,
    // `EOPNOTSUPP`. Linux: `ENOTTY`, `EOPNOTSUPP`.
    let unsupported: &[i32] = if cfg!(windows) {
        &[1, 50]
    } else if cfg!(target_vendor = "apple") {
        &[25, 45, 102]
    } else {
        &[25, 95]
    };
    matches!(
        error.kind(),
        ErrorKind::Unsupported | ErrorKind::InvalidInput
    ) || error
        .raw_os_error()
        .is_some_and(|code| unsupported.contains(&code))
}

/// [`write_atomic`], with `flush` in place of [`File::sync_all`].
fn write_and_flush(
    path: &Path,
    bytes: &[u8],
    flush: impl Fn(&File) -> std::io::Result<()>,
) -> Result<(), NetError> {
    // A name no other process or call is writing, so concurrent writers never share a file.
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("{}.{n}.tmp", std::process::id()));
    let write = || {
        let mut file = File::create(&tmp)?;
        file.write_all(bytes)?;
        // On the disk before the rename is: else a computer that loses power just after can find
        // the new name on an empty file, the copy before it gone. A drive that has no such
        // operation saves without it. Any other error is a save that failed, and the copy before
        // stays.
        flush(&file).or_else(|error| no_flush_here(&error).then_some(()).ok_or(error))?;
        drop(file);
        fs::rename(&tmp, path)
    };
    write().map_err(|source| {
        // A full disk stays as full as it was. Best effort: the write's own error is the one to give.
        let _ = fs::remove_file(&tmp);
        NetError::Cache {
            path: path.to_owned(),
            source,
        }
    })
}

/// The 64-bit FNV-1a hash (Fowler, Noll and Vo), stable across platforms and releases.
fn fnv1a64(bytes: &[u8]) -> u64 {
    fnv1a64_on(0xcbf2_9ce4_8422_2325, bytes)
}

/// [`fnv1a64`] of what `hash` is the hash of, with `bytes` after it.
fn fnv1a64_on(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a64_matches_published_vectors() {
        // Test vectors from the FNV reference page (Noll, "FNV Hash").
        assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn a_stored_body_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path().join("sub"));
        assert_eq!(cache.get("https://example.test/a").unwrap(), None);
        cache.put("https://example.test/a", b"abc", 42).unwrap();
        let entry = cache.get("https://example.test/a").unwrap().unwrap();
        assert_eq!(entry.body, b"abc");
        assert_eq!(entry.fetched_at_s, 42);
        assert_eq!(cache.get("https://example.test/b").unwrap(), None);
    }

    #[test]
    fn another_urls_entry_in_the_slot_reads_as_a_miss() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path());
        cache.put("https://example.test/a", b"abc", 1).unwrap();
        // Forge a collision: move a's file into b's slot.
        let (a, b) = ("https://example.test/a", "https://example.test/b");
        fs::rename(cache.path(a, "answer"), cache.path(b, "answer")).unwrap();
        assert_eq!(cache.get(b).unwrap(), None);
        // The same in the two files of an older release.
        save_as_0_2_2(&cache, a, b"abc", 1);
        for extension in ["json", "bin"] {
            fs::rename(cache.path(a, extension), cache.path(b, extension)).unwrap();
        }
        assert_eq!(cache.get(b).unwrap(), None);
    }

    /// Saves `body` for `url` in the two files that release 0.2 and earlier wrote.
    fn save_as_0_2_2(cache: &Cache, url: &str, body: &[u8], fetched_at_s: u64) {
        fs::create_dir_all(cache.dir()).unwrap();
        fs::write(cache.path(url, "bin"), body).unwrap();
        let meta = format!(r#"{{"url":"{url}","fetched_at_s":{fetched_at_s}}}"#);
        fs::write(cache.path(url, "json"), meta).unwrap();
    }

    /// The entry's body and time.
    fn read(cache: &Cache, url: &str) -> Option<(Vec<u8>, u64)> {
        let entry = cache.get(url).unwrap()?;
        Some((entry.body, entry.fetched_at_s))
    }

    /// A cache filled at home by release 0.2 still answers at the field after an update. A later save
    /// goes ahead of it, and so does a copy that 0.2, still installed beside, saved later than that.
    #[test]
    fn a_copy_an_older_release_saved_still_answers() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path());
        save_as_0_2_2(&cache, "u", b"old", 100);
        assert_eq!(read(&cache, "u"), Some((b"old".to_vec(), 100)));
        cache.put("u", b"new", 200).unwrap();
        assert_eq!(read(&cache, "u"), Some((b"new".to_vec(), 200)));
        save_as_0_2_2(&cache, "u", b"newer", 300);
        assert_eq!(read(&cache, "u"), Some((b"newer".to_vec(), 300)));
        // Where one of the two is damaged, the other answers, under its own date.
        fs::write(cache.path("u", "json"), b"").unwrap();
        assert_eq!(read(&cache, "u"), Some((b"new".to_vec(), 200)));
        save_as_0_2_2(&cache, "u", b"old", 100);
        fs::write(cache.path("u", "answer"), b"").unwrap();
        assert_eq!(read(&cache, "u"), Some((b"old".to_vec(), 100)));
    }

    /// A copy an older release saved while the clock ran years fast doesn't stand in front of what
    /// is fetched once the clock is right.
    #[test]
    fn a_copy_from_the_future_gives_way_to_a_new_one() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path());
        save_as_0_2_2(&cache, "u", b"wrongly dated", 2_000_000_000);
        cache.put("u", b"today's", 1_700_000_000).unwrap();
        assert_eq!(
            read(&cache, "u"),
            Some((b"today's".to_vec(), 1_700_000_000))
        );
        // One dated before is left, for an older release that shares the folder.
        save_as_0_2_2(&cache, "u", b"older", 1_600_000_000);
        cache.put("u", b"today's", 1_700_000_000).unwrap();
        assert!(cache.path("u", "json").exists() && cache.path("u", "bin").exists());
    }

    /// Every cut and every changed byte of a saved file is caught: none reads as an answer, or
    /// under another date. A byte changed in the URL reads as another URL's file, a miss.
    #[test]
    fn a_damaged_file_never_reads_as_an_answer() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path());
        cache
            .put("u", b"{\"wind\": 12.5}\n", 1_700_000_000)
            .unwrap();
        let path = cache.path("u", "answer");
        let whole = fs::read(&path).unwrap();
        for cut in 0..whole.len() {
            fs::write(&path, &whole[..cut]).unwrap();
            assert!(
                matches!(cache.get("u"), Err(NetError::CorruptEntry { .. })),
                "cut to {cut} bytes"
            );
        }
        for at in 0..whole.len() {
            let mut bent = whole.clone();
            bent[at] ^= 1;
            fs::write(&path, &bent).unwrap();
            assert!(!matches!(cache.get("u"), Ok(Some(_))), "byte {at} changed");
        }
        fs::write(&path, &whole).unwrap();
        assert!(cache.get("u").unwrap().is_some());
    }

    /// A program stopped in the middle of a save leaves its temporary file and nothing else: the
    /// copy before answers, whole, under its own date.
    #[test]
    fn a_save_cut_off_leaves_the_copy_before() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path());
        cache.put("u", b"good", 100).unwrap();
        let unfinished = cache.path("u", "answer").with_extension("1.0.tmp");
        fs::write(unfinished, b"{\"url\":\"u\",\"fetched").unwrap();
        assert_eq!(read(&cache, "u"), Some((b"good".to_vec(), 100)));
        // Exactly one file changes hands in a save, so no moment leaves a body beside another date.
        cache.put("u", b"better", 200).unwrap();
        let saved: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_none_or(|e| e != "tmp"))
            .collect();
        assert_eq!(saved, [cache.path("u", "answer")]);
    }

    /// A flush that fails, on a stick pulled out or a full disk, is a save that failed: the copy
    /// before stays and answers, and nothing is left beside it. A drive with no such operation saves.
    #[test]
    fn a_flush_that_fails_keeps_the_copy_before() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path());
        cache.put("u", b"good", 1).unwrap();
        let path = cache.path("u", "answer");
        let before = fs::read(&path).unwrap();
        let input_output = std::io::Error::from_raw_os_error(if cfg!(windows) { 1117 } else { 5 });
        assert!(!no_flush_here(&input_output));
        for failed in [
            ErrorKind::StorageFull,
            ErrorKind::QuotaExceeded,
            ErrorKind::Other,
        ] {
            let error = write_and_flush(&path, b"new", |_: &File| Err(failed.into())).unwrap_err();
            assert!(matches!(error, NetError::Cache { .. }), "{error}");
            assert_eq!(fs::read(&path).unwrap(), before, "{failed}");
            assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1, "{failed}");
        }
        write_and_flush(&path, b"new", |_: &File| Err(ErrorKind::Unsupported.into())).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        let no_such = std::io::Error::from_raw_os_error(if cfg!(windows) { 1 } else { 25 });
        assert!(no_flush_here(&no_such));
    }

    /// A save that fails takes its temporary file away, so a full disk isn't filled further, and
    /// leaves the copy before.
    #[test]
    fn a_save_that_fails_leaves_nothing_behind() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path());
        // A folder in the file's place: the rename fails, on every system.
        fs::create_dir_all(cache.path("u", "answer").join("in-the-way")).unwrap();
        assert!(matches!(
            cache.put("u", b"x", 1),
            Err(NetError::Cache { .. })
        ));
        let left: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(left, [cache.path("u", "answer").file_name().unwrap()]);
    }

    /// Two writers of one URL and a reader, all at once: every read is one writer's answer, whole,
    /// under the date it was saved with.
    #[test]
    fn two_writers_at_once_leave_one_whole_answer() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path());
        let answer = |writer: u64| vec![b'a' + u8::try_from(writer).unwrap(); 5_000];
        cache.put("u", &answer(0), 0).unwrap();
        std::thread::scope(|scope| {
            for writer in 0..2 {
                let cache = &cache;
                scope.spawn(move || {
                    for _ in 0..40 {
                        // Windows refuses to rename over a file another thread has open: that save
                        // fails, and the one before stands.
                        let saved = cache.put("u", &answer(writer), writer);
                        assert!(cfg!(windows) || saved.is_ok(), "{saved:?}");
                    }
                });
            }
            for _ in 0..400 {
                match cache.get("u") {
                    Ok(entry) => {
                        let entry = entry.unwrap();
                        assert_eq!(entry.body, answer(entry.fetched_at_s));
                    }
                    // Windows refuses to open a file another thread is renaming over.
                    Err(_) if cfg!(windows) => {}
                    Err(error) => panic!("{error}"),
                }
            }
        });
    }

    /// `platform_dir_from` with the environment given as pairs.
    fn dir_with(os: &str, vars: &[(&str, &str)]) -> Option<PathBuf> {
        platform_dir_from(os, |name| {
            vars.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| OsString::from(value))
        })
    }

    #[test]
    fn platform_dirs_follow_each_systems_convention() {
        let home = [("HOME", "/home/u")];
        assert_eq!(
            dir_with("macos", &[("HOME", "/Users/u")]),
            Some(PathBuf::from("/Users/u/Library/Caches/co.fusionspace.hpr"))
        );
        assert_eq!(
            dir_with("windows", &[("LOCALAPPDATA", "C:/Users/u/AppData/Local")]),
            Some(PathBuf::from(
                "C:/Users/u/AppData/Local/FusionSpace/hpr/cache"
            ))
        );
        assert_eq!(
            dir_with("linux", &home),
            Some(PathBuf::from("/home/u/.cache/fusionspace-hpr"))
        );
        // Whether a path is absolute is the host's rule, and `/var/cache/u` has no drive letter
        // for Windows; the XDG branch only ever runs on Unix hosts.
        #[cfg(unix)]
        assert_eq!(
            dir_with(
                "freebsd",
                &[("HOME", "/home/u"), ("XDG_CACHE_HOME", "/var/cache/u")]
            ),
            Some(PathBuf::from("/var/cache/u/fusionspace-hpr"))
        );
    }

    /// ADR-199 §4: the folders are FusionSpace HPR's, and no platform's path names the old
    /// `hpr-sim` folder, which is not read.
    #[test]
    fn platform_dirs_are_fusionspace_hprs_not_hpr_sims() {
        let vars = [
            ("HOME", "/home/u"),
            ("LOCALAPPDATA", "C:/L"),
            ("XDG_CACHE_HOME", "/x"),
        ];
        for os in ["macos", "windows", "linux", "freebsd"] {
            let dir = dir_with(os, &vars).unwrap();
            let text = dir.to_string_lossy().replace('\\', "/");
            assert!(!text.contains("hpr-sim"), "{os}: {text}");
            assert!(
                text.ends_with("/co.fusionspace.hpr")
                    || text.ends_with("/FusionSpace/hpr/cache")
                    || text.ends_with("/fusionspace-hpr"),
                "{os}: {text}"
            );
        }
    }

    #[test]
    fn platform_dir_skips_what_the_conventions_skip() {
        // A relative or empty XDG_CACHE_HOME is ignored, per the XDG Base Directory Specification.
        for xdg in ["relative/cache", ""] {
            assert_eq!(
                dir_with("linux", &[("HOME", "/home/u"), ("XDG_CACHE_HOME", xdg)]),
                Some(PathBuf::from("/home/u/.cache/fusionspace-hpr"))
            );
        }
        // Windows reads LOCALAPPDATA, never HOME; nothing named, no folder.
        assert_eq!(dir_with("windows", &[("HOME", "/home/u")]), None);
        assert_eq!(dir_with("macos", &[("HOME", "")]), None);
        assert_eq!(dir_with("linux", &[]), None);
    }

    #[test]
    fn hpr_cache_dir_overrides_every_platform() {
        for os in ["macos", "windows", "linux"] {
            let vars = [
                ("HPR_CACHE_DIR", "/tmp/hpr"),
                ("HOME", "/home/u"),
                ("LOCALAPPDATA", "C:/L"),
                ("XDG_CACHE_HOME", "/x"),
            ];
            assert_eq!(dir_with(os, &vars), Some(PathBuf::from("/tmp/hpr")));
        }
        // An empty override is no override.
        assert_eq!(
            dir_with("linux", &[("HPR_CACHE_DIR", ""), ("HOME", "/home/u")]),
            Some(PathBuf::from("/home/u/.cache/fusionspace-hpr"))
        );
    }

    #[test]
    fn corrupt_metadata_is_an_error_not_a_miss() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path());
        for extension in ["answer", "json"] {
            fs::write(cache.path("u", extension), b"{not json").unwrap();
            assert!(matches!(cache.get("u"), Err(NetError::CorruptEntry { .. })));
        }
    }
}
