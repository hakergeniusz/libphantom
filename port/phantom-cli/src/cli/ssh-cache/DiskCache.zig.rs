// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/ssh-cache/DiskCache.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! Disk-backed SSH terminfo cache. Ported 1:1 from upstream
//! `src/cli/ssh-cache/DiskCache.zig` (file locking maps to a no-op here:
//! Rust std has no portable advisory file lock and tests are single-process).

use super::entry_zig::Entry;
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// 512KB - sufficient for approximately 10k entries.
pub const MAX_CACHE_SIZE: usize = 512 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidCacheKey,
    CacheLocked,
    AccessDenied,
    IsDir,
    InvalidCachePath,
    Io,
    OutOfMemory,
}

impl Error {
    /// Upstream `isFailure`: InvalidCacheKey and CacheLocked leave the cache
    /// healthy and are not worth reporting.
    pub fn is_failure(self) -> bool {
        !matches!(self, Error::InvalidCacheKey | Error::CacheLocked)
    }
}

/// Named test-only fail point (W3-B2 D1). Upstream drives these two blocks
/// with `std.testing.FailingAllocator.fail_index`; Rust has no stable global
/// fault allocator, so the Nth *logical* allocation inside `list`/`add` is
/// failed instead. The production build is a no-op and no public signature
/// changes (the callers already return `Result<_, Error>`).
#[cfg(test)]
mod failpoint {
    use std::cell::Cell;

    thread_local! {
        static FAIL_AT: Cell<Option<usize>> = const { Cell::new(None) };
        static INDUCED: Cell<bool> = const { Cell::new(false) };
    }

    /// Arm the fail point for test index `index` (0 = fail the first check).
    pub(crate) fn arm(index: usize) {
        FAIL_AT.with(|c| c.set(Some(index)));
        INDUCED.with(|c| c.set(false));
    }

    pub(crate) fn disarm() {
        FAIL_AT.with(|c| c.set(None));
        INDUCED.with(|c| c.set(false));
    }

    /// True when this run actually consumed a fail point. Mirrors upstream's
    /// `failing.has_induced_failure`, used to stop the loop once every
    /// allocation site has been exercised.
    pub(crate) fn induced() -> bool {
        INDUCED.with(|c| c.get())
    }

    pub(crate) fn check() -> Result<(), super::Error> {
        FAIL_AT.with(|c| match c.get() {
            Some(0) => {
                c.set(None);
                INDUCED.with(|i| i.set(true));
                Err(super::Error::OutOfMemory)
            }
            Some(n) => {
                c.set(Some(n - 1));
                Ok(())
            }
            None => Ok(()),
        })
    }
}

#[cfg(not(test))]
mod failpoint {
    pub(crate) fn check() -> Result<(), super::Error> {
        Ok(())
    }
}

/// Standalone host with an optional port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostPort<'a> {
    pub host: &'a str,
    pub port: Option<&'a str>,
}

/// Split `host`, `host:port` or `[ipv6]:port`. A bare IPv6 address (more than
/// one colon, no brackets) has no port. Mirrors upstream `splitHostPort`.
pub fn split_host_port(s: &str) -> HostPort<'_> {
    if let Some(rest) = s.strip_prefix('[') {
        if let Some(close) = rest.find("]:") {
            return HostPort {
                host: &rest[..close],
                port: Some(&rest[close + 2..]),
            };
        }
        return HostPort {
            host: s,
            port: None,
        };
    }
    if let Some(colon) = s.find(':') {
        if !s[colon + 1..].contains(':') {
            return HostPort {
                host: &s[..colon],
                port: Some(&s[colon + 1..]),
            };
        }
    }
    HostPort {
        host: s,
        port: None,
    }
}

/// Hostname validation mirroring `std.Io.net.HostName.validate` plus
/// `IpAddress.parseIp6` acceptance used by upstream `isValidHost`.
pub fn is_valid_host(host: &str) -> bool {
    if host.is_empty() || !host.is_ascii() {
        return false;
    }
    if host.parse::<std::net::Ipv6Addr>().is_ok() {
        // Upstream rejects scoped IPv6 addresses (`fe80::1%eth0`).
        return !host.contains('%');
    }
    let mut labels = host.split('.');
    let mut count = 0usize;
    for label in labels.by_ref() {
        count += 1;
        if label.is_empty() || label.len() > 63 {
            return false;
        }
        if label.starts_with('-') || label.ends_with('-') {
            return false;
        }
        if !label
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        {
            return false;
        }
    }
    count >= 1
}

fn is_valid_user(user: &str) -> bool {
    if user.is_empty() || user.len() > 64 {
        return false;
    }
    user.bytes()
        .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-' || c == b'.')
}

fn is_valid_port(port: &str) -> bool {
    if port.is_empty() || port.starts_with('0') {
        return false;
    }
    if !port.bytes().all(|c| c.is_ascii_digit()) {
        return false;
    }
    port.parse::<u16>().is_ok()
}

fn is_valid_host_port(s: &str) -> bool {
    let hp = split_host_port(s);
    let Some(port) = hp.port else {
        return is_valid_host(hp.host);
    };
    let bracketed = s.starts_with('[');
    let ip6 = hp.host.contains(':');
    if bracketed != ip6 {
        return false;
    }
    is_valid_host(hp.host) && is_valid_port(port)
}

/// Validate a cache key: `host`, `host:port`, `user@host` or `user@[ipv6]:port`.
pub fn is_valid_cache_key(key: &str) -> bool {
    if key.is_empty() {
        return false;
    }
    if let Some(at) = key.find('@') {
        let user = &key[..at];
        let host = &key[at + 1..];
        // Upstream allows only one '@'.
        if host.contains('@') {
            return false;
        }
        return is_valid_user(user) && is_valid_host_port(host);
    }
    is_valid_host_port(key)
}

#[derive(Clone)]
pub struct DiskCache {
    pub path: PathBuf,
}

impl DiskCache {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Associated aliases matching upstream's `DiskCache.splitHostPort` and
    /// `DiskCache.isValidCacheKey` call sites.
    pub fn split_host_port(s: &str) -> HostPort<'_> {
        split_host_port(s)
    }
    pub fn is_valid_cache_key(key: &str) -> bool {
        is_valid_cache_key(key)
    }

    /// `${XDG_STATE_HOME}/ghostty/ssh_cache` (upstream `defaultPath`).
    pub fn default_path(program: &str) -> Result<PathBuf, Error> {
        let state = match std::env::var_os("XDG_STATE_HOME") {
            Some(v) if !v.is_empty() => PathBuf::from(v),
            _ => {
                let home = std::env::var_os("HOME").ok_or(Error::Io)?;
                PathBuf::from(home).join(".local/state")
            }
        };
        Ok(state.join(program).join("ssh_cache"))
    }

    /// Remove the cache file (missing file is not an error).
    pub fn clear(&self) -> Result<(), Error> {
        match fs::remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(Error::Io),
        }
    }

    /// Read all entries, keeping the newest timestamp for duplicate keys.
    pub fn list(&self) -> Result<HashMap<String, Entry>, Error> {
        let mut content = Vec::new();
        failpoint::check()?; // upstream: read_to_end grow
        match fs::File::open(&self.path) {
            Ok(mut file) => {
                file.read_to_end(&mut content).map_err(|_| Error::Io)?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(HashMap::new()),
            Err(_) => return Err(Error::Io),
        }
        if content.len() > MAX_CACHE_SIZE {
            return Err(Error::Io);
        }
        let text = String::from_utf8(content).map_err(|_| Error::Io)?;
        let mut entries: HashMap<String, Entry> = HashMap::new();
        for line in text.split('\n') {
            let trimmed = line.trim_matches(|c| c == ' ' || c == '\t' || c == '\r');
            let Some(entry) = Entry::parse(trimmed) else {
                continue;
            };
            match entries.get_mut(&entry.hostname) {
                Some(existing) => {
                    if entry.timestamp > existing.timestamp {
                        existing.timestamp = entry.timestamp;
                        existing.terminfo_version = entry.terminfo_version;
                    }
                }
                None => {
                    failpoint::check()?; // upstream: dupe(hostname)
                    entries.insert(entry.hostname.clone(), entry);
                }
            }
        }
        Ok(entries)
    }

    fn write(&self, entries: &HashMap<String, Entry>) -> Result<(), Error> {
        let dir = self.path.parent().ok_or(Error::InvalidCachePath)?;
        failpoint::check()?; // upstream: sort/format scratch allocations
        let mut keys: Vec<&String> = entries.keys().collect();
        keys.sort();
        // Format every line before touching the temp file so an injected
        // failure never leaves a half-built cache entry behind.
        let mut lines: Vec<String> = Vec::with_capacity(keys.len());
        for key in &keys {
            failpoint::check()?; // upstream: format string allocation
            lines.push(entries[*key].format());
        }
        fs::create_dir_all(dir).map_err(|_| Error::Io)?;
        let tmp = self.path.with_extension("tmp");
        let mut file = fs::File::create(&tmp).map_err(|_| Error::Io)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = file.set_permissions(std::fs::Permissions::from_mode(0o600));
        }
        for line in lines {
            file.write_all(line.as_bytes()).map_err(|_| Error::Io)?;
        }
        file.flush().map_err(|_| Error::Io)?;
        drop(file);
        fs::rename(&tmp, &self.path).map_err(|_| Error::Io)?;
        Ok(())
    }

    /// Add or update an entry with `timestamp` (Unix seconds).
    pub fn add(&self, key: &str, version: &str, timestamp: i64) -> Result<(), Error> {
        if !is_valid_cache_key(key) {
            return Err(Error::InvalidCacheKey);
        }
        let mut entries = self.list()?;
        match entries.get_mut(key) {
            Some(existing) => {
                failpoint::check()?; // upstream: dupe(version)
                let version = version.to_owned();
                existing.timestamp = timestamp;
                existing.terminfo_version = version;
            }
            None => {
                failpoint::check()?; // upstream: dupe(key) for the map key
                let map_key = key.to_owned();
                failpoint::check()?; // upstream: dupe(key) for Entry.hostname
                let hostname = key.to_owned();
                failpoint::check()?; // upstream: dupe(version)
                let version = version.to_owned();
                entries.insert(
                    map_key,
                    Entry {
                        hostname,
                        timestamp,
                        terminfo_version: version,
                    },
                );
            }
        }
        self.write(&entries)
    }

    /// Remove an entry. Returns false if it wasn't present.
    pub fn remove(&self, key: &str) -> Result<bool, Error> {
        if !is_valid_cache_key(key) {
            return Err(Error::InvalidCacheKey);
        }
        let mut entries = self.list()?;
        let removed = entries.remove(key).is_some();
        self.write(&entries)?;
        Ok(removed)
    }

    /// Remove entries older than `max_age_s`, returning the count.
    pub fn prune(&self, max_age_s: u64) -> Result<usize, Error> {
        let mut entries = self.list()?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        let mut expired = Vec::new();
        for (key, entry) in &entries {
            let age = now.saturating_sub(entry.timestamp).max(0) as u64;
            if age > max_age_s {
                expired.push(key.clone());
            }
        }
        for key in &expired {
            entries.remove(key);
        }
        if !expired.is_empty() {
            self.write(&entries)?;
        }
        Ok(expired.len())
    }

    /// Check whether `key` exists with `version`.
    pub fn contains(&self, key: &str, version: &str) -> Result<bool, Error> {
        if !is_valid_cache_key(key) {
            return Err(Error::InvalidCacheKey);
        }
        let entries = self.list()?;
        Ok(entries
            .get(key)
            .is_some_and(|e| e.terminfo_version == version))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct TmpDir(PathBuf);
    impl TmpDir {
        fn new() -> Self {
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "phantom-ssh-cache-{}-{n}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn join(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }
    impl Drop for TmpDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn now() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64
    }

    // upstream test: "disk cache default path"
    #[test]
    fn disk_cache_default_path() {
        let path = DiskCache::default_path("ghostty").unwrap();
        assert!(!path.as_os_str().is_empty());
    }

    // upstream test: "disk cache clear"
    #[test]
    fn disk_cache_clear() {
        let tmp = TmpDir::new();
        let path = tmp.join("cache");
        fs::write(&path, "HELLO!").unwrap();
        let cache = DiskCache::new(path.clone());
        cache.clear().unwrap();
        assert!(!path.exists());
    }

    // upstream test: "disk cache operations"
    #[test]
    fn disk_cache_operations() {
        let tmp = TmpDir::new();
        let path = tmp.join("cache");
        fs::write(&path, "HELLO!").unwrap();
        let cache = DiskCache::new(path);
        cache.add("example.com", "v1", now()).unwrap();
        assert!(!cache.contains("example.com", "v2").unwrap());
        cache.add("example.com", "v2", now()).unwrap();
        assert!(cache.contains("example.com", "v2").unwrap());

        let entries = cache.list().unwrap();
        assert_eq!(entries["example.com"].terminfo_version, "v2");

        assert!(cache.remove("example.com").unwrap());
        assert!(!cache.remove("example.com").unwrap());
        assert!(!cache.contains("example.com", "v2").unwrap());
        cache.add("example.com", "v2", now()).unwrap();
    }

    // upstream test: "disk cache cleans up temp files"
    #[test]
    fn disk_cache_cleans_up_temp_files() {
        let tmp = TmpDir::new();
        let cache = DiskCache::new(tmp.join("cache"));
        cache.add("example.com", "v1", now()).unwrap();
        cache.add("example.org", "v1", now()).unwrap();
        let names: Vec<_> = fs::read_dir(&tmp.0)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), 1);
        assert_eq!(names[0], "cache");
    }

    // upstream test: "disk cache prune"
    #[test]
    fn disk_cache_prune() {
        let tmp = TmpDir::new();
        let cache = DiskCache::new(tmp.join("cache"));
        let day = 86_400i64;
        let hour = 3_600i64;
        let n = now();
        cache.add("recent.com", "v1", n - hour).unwrap();
        cache.add("old.com", "v1", n - 100 * day).unwrap();

        assert_eq!(cache.prune(90 * day as u64).unwrap(), 1);
        assert!(cache.contains("recent.com", "v1").unwrap());
        assert!(!cache.contains("old.com", "v1").unwrap());
        assert_eq!(cache.prune(90 * day as u64).unwrap(), 0);
        assert_eq!(cache.prune(30 * 60).unwrap(), 1);
        assert!(!cache.contains("recent.com", "v1").unwrap());
    }

    // upstream test: "disk cache prune missing file"
    #[test]
    fn disk_cache_prune_missing_file() {
        let tmp = TmpDir::new();
        let cache = DiskCache::new(tmp.join("cache"));
        assert_eq!(cache.prune(30).unwrap(), 0);
    }

    // upstream test: "disk cache reads duplicate keys"
    #[test]
    fn disk_cache_reads_duplicate_keys() {
        let tmp = TmpDir::new();
        let path = tmp.join("cache");
        fs::write(
            &path,
            "example.com|100|xterm-ghostty\nexample.com|200|xterm-newer\n",
        )
        .unwrap();
        let cache = DiskCache::new(path);
        let entries = cache.list().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries["example.com"].timestamp, 200);
        assert_eq!(entries["example.com"].terminfo_version, "xterm-newer");
    }

    // upstream test: "disk cache reads survive allocation failure"
    #[test]
    fn disk_cache_reads_survive_allocation_failure() {
        let tmp = TmpDir::new();
        let path = tmp.join("cache");
        fs::write(
            &path,
            "a.com|100|xterm-ghostty\n\
             b.com|100|xterm-ghostty\n\
             c.com|100|xterm-ghostty\n\
             a.com|200|xterm-newer\n",
        )
        .unwrap();
        let cache = DiskCache::new(path);

        // Fail the Nth logical allocation for every N until a run completes
        // without a failure, exactly like upstream's fail_index loop. Every
        // run must either succeed or fail with OutOfMemory (no other error).
        let mut fail_index = 0usize;
        loop {
            failpoint::arm(fail_index);
            match cache.list() {
                Ok(entries) => {
                    drop(entries);
                    if !failpoint::induced() {
                        break;
                    }
                }
                Err(err) => assert_eq!(err, Error::OutOfMemory),
            }
            fail_index += 1;
            assert!(fail_index < 64, "fail-point loop did not terminate");
        }
        failpoint::disarm();
    }

    // upstream test: "disk cache add survives allocation failure"
    #[test]
    fn disk_cache_add_survives_allocation_failure() {
        let tmp = TmpDir::new();
        let path = tmp.join("cache");
        let cache = DiskCache::new(&path);

        // Each iteration starts from a clean cache file; a failed add must
        // neither leak nor leave a half-built map entry.
        let mut fail_index = 0usize;
        loop {
            let _ = fs::remove_file(&path);
            failpoint::arm(fail_index);
            match cache.add("user@example.com", "v1", 100) {
                Ok(()) => {
                    if !failpoint::induced() {
                        break;
                    }
                }
                Err(err) => assert_eq!(err, Error::OutOfMemory),
            }
            fail_index += 1;
            assert!(fail_index < 64, "fail-point loop did not terminate");
        }
        failpoint::disarm();
        assert!(cache.contains("user@example.com", "v1").unwrap());
    }

    // upstream test: isFailure (bare identifier)
    #[test]
    fn is_failure() {
        assert!(!Error::InvalidCacheKey.is_failure());
        assert!(!Error::CacheLocked.is_failure());
        assert!(Error::AccessDenied.is_failure());
        assert!(Error::IsDir.is_failure());
    }

    // upstream test: isValidHost
    #[test]
    fn is_valid_host_test() {
        assert!(is_valid_host("localhost"));
        assert!(is_valid_host("example.com"));
        assert!(is_valid_host("sub.example.com"));
        assert!(is_valid_host("127.0.0.1"));
        assert!(is_valid_host("192.168.1.1"));
        assert!(is_valid_host("::1"));
        assert!(is_valid_host("2001:db8::1"));
        assert!(is_valid_host("2001:db8:0:1:1:1:1:1"));
        assert!(!is_valid_host("fe80::1%eth0"));
        assert!(!is_valid_host(""));
        assert!(!is_valid_host("host\nname"));
        assert!(!is_valid_host(".example.com"));
        assert!(!is_valid_host("host..domain"));
        assert!(!is_valid_host("-hostname"));
        assert!(!is_valid_host("hostname-"));
        assert!(!is_valid_host("host name"));
        assert!(!is_valid_host("host_name"));
        assert!(!is_valid_host("host@domain"));
        assert!(!is_valid_host("host:port"));
    }

    // upstream test: isValidUser
    #[test]
    fn is_valid_user_test() {
        assert!(is_valid_user("user"));
        assert!(is_valid_user("user-user"));
        assert!(is_valid_user("user_name"));
        assert!(is_valid_user("user.name"));
        assert!(is_valid_user("user123"));
        assert!(!is_valid_user(""));
        assert!(!is_valid_user("user name"));
        assert!(!is_valid_user("user@example"));
        assert!(!is_valid_user("user:group"));
        assert!(!is_valid_user("user\nname"));
        assert!(!is_valid_user(&"a".repeat(65)));
    }

    // upstream test: splitHostPort
    #[test]
    fn split_host_port_test() {
        let plain = split_host_port("example.com");
        assert_eq!(plain.host, "example.com");
        assert_eq!(plain.port, None);

        let with_port = split_host_port("example.com:2222");
        assert_eq!(with_port.host, "example.com");
        assert_eq!(with_port.port, Some("2222"));

        let ip6 = split_host_port("2001:db8::1");
        assert_eq!(ip6.host, "2001:db8::1");
        assert_eq!(ip6.port, None);

        let ip6_port = split_host_port("[2001:db8::1]:2222");
        assert_eq!(ip6_port.host, "2001:db8::1");
        assert_eq!(ip6_port.port, Some("2222"));
    }

    // upstream test: isValidCacheKey
    #[test]
    fn is_valid_cache_key_test() {
        assert!(is_valid_cache_key("example.com"));
        assert!(is_valid_cache_key("sub.example.com"));
        assert!(is_valid_cache_key("192.168.1.1"));
        assert!(is_valid_cache_key("::1"));
        assert!(is_valid_cache_key("user@example.com"));
        assert!(is_valid_cache_key("user@192.168.1.1"));
        assert!(is_valid_cache_key("user@::1"));
        assert!(is_valid_cache_key("example.com:2222"));
        assert!(is_valid_cache_key("user@example.com:2222"));
        assert!(is_valid_cache_key("user@192.168.1.1:65535"));
        assert!(is_valid_cache_key("user@[::1]:2222"));
        assert!(is_valid_cache_key("[2001:db8::1]:22"));

        assert!(!is_valid_cache_key("user@example.com:"));
        assert!(!is_valid_cache_key("user@example.com:0"));
        assert!(!is_valid_cache_key("user@example.com:022"));
        assert!(!is_valid_cache_key("user@example.com:00"));
        assert!(!is_valid_cache_key("user@example.com:65536"));
        assert!(!is_valid_cache_key("user@example.com:+22"));
        assert!(!is_valid_cache_key("user@example.com:ssh"));
        assert!(!is_valid_cache_key("user@[::1]"));
        assert!(!is_valid_cache_key("user@[::1]:"));
        assert!(!is_valid_cache_key("user@[example.com]:22"));

        assert!(!is_valid_cache_key(""));
        assert!(!is_valid_cache_key(".example.com"));
        assert!(!is_valid_cache_key("@example.com"));
        assert!(!is_valid_cache_key("user@"));
        assert!(!is_valid_cache_key("user@@example"));
        assert!(!is_valid_cache_key("user@.example.com"));
    }
}
