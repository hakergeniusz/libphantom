// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/ssh_cache.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! Manage the SSH terminfo cache. Ported 1:1 from upstream
//! `src/cli/ssh_cache.zig`, including query matching, timestamp/age
//! formatting and its 6 test blocks.

use super::args::{self, ArgIter, CliArgs, Error, FieldSpec};
use super::ghostty::{RunError, RunError::ActionHelpRequested};
use std::time::{SystemTime, UNIX_EPOCH};

#[path = "ssh-cache/Entry.zig.rs"]
pub mod entry_zig;
pub use entry_zig::Entry;

#[path = "ssh-cache/DiskCache.zig.rs"]
pub mod disk_cache;
pub use disk_cache::DiskCache;

/// Upstream `Options`. `prune` is a duration in nanoseconds.
#[derive(Default)]
pub struct Options {
    pub clear: bool,
    pub add: Option<String>,
    pub remove: Option<String>,
    pub prune: Option<u64>,
}

impl Options {
    pub fn deinit(&self) {}
}

fn parse_duration(v: &str) -> Result<u64, Error> {
    let (number, unit) = match v.chars().last() {
        Some(c) if c.is_ascii_alphabetic() => (&v[..v.len() - 1], c),
        _ => (v, 's'),
    };
    let n = number.parse::<u64>().map_err(|_| Error::InvalidValue)?;
    let per_unit = match unit {
        's' => 1u64,
        'm' => 60,
        'h' => 3_600,
        'd' => 86_400,
        'w' => 604_800,
        'y' => 31_536_000,
        _ => return Err(Error::InvalidValue),
    };
    n.checked_mul(per_unit)
        .and_then(|secs| secs.checked_mul(1_000_000_000))
        .ok_or(Error::InvalidValue)
}

impl CliArgs for Options {
    fn fields() -> Vec<FieldSpec> {
        vec![
            FieldSpec::new("clear"),
            FieldSpec::new("add"),
            FieldSpec::new("remove"),
            FieldSpec::new("prune"),
        ]
    }
    fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
        match key {
            "clear" => self.clear = args::parse_bool(value.unwrap_or("t"))?,
            "add" => self.add = Some(value.ok_or(Error::ValueRequired)?.to_owned()),
            "remove" => self.remove = Some(value.ok_or(Error::ValueRequired)?.to_owned()),
            "prune" => self.prune = Some(parse_duration(value.ok_or(Error::ValueRequired)?)?),
            _ => return Err(Error::InvalidField),
        }
        Ok(())
    }
    fn has_help() -> bool {
        true
    }
    fn help(&mut self) -> Result<(), Error> {
        Err(Error::Other("ActionHelpRequested"))
    }
}

/// Manage the SSH terminfo cache for automatic remote host setup.
pub fn run() -> Result<u8, RunError> {
    let mut opts = Options::default();
    let mut query: Option<String> = None;
    let mut flags: Vec<String> = Vec::new();

    let mut iter = args::args_iterator(std::env::args().collect());
    while let Some(arg) = iter.next() {
        let is_host_flag = arg.starts_with("--host=");
        if is_host_flag {
            eprintln!(
                "Warning: --host is deprecated; pass the destination directly, e.g. `ghostty +ssh-cache {}`.",
                &arg["--host=".len()..]
            );
        }
        let dest = if is_host_flag {
            Some(arg["--host=".len()..].to_owned())
        } else if !arg.starts_with('-') {
            Some(arg.clone())
        } else {
            None
        };
        if let Some(d) = dest {
            if query.is_some() {
                eprintln!("Error: only one destination may be specified.");
                return Ok(2);
            }
            query = Some(d);
        } else {
            flags.push(arg);
        }
    }

    let mut iter = args::SliceIterator::from_vec(flags);
    match args::parse(&mut opts, &mut iter) {
        Ok(()) => {}
        Err(Error::Other("ActionHelpRequested")) => return Err(ActionHelpRequested),
        Err(Error::InvalidField) => {
            eprintln!("Error: unknown flag.");
            return Ok(2);
        }
        Err(Error::InvalidValue) | Err(Error::ValueRequired) => {
            eprintln!("Error: invalid flag value.");
            return Ok(2);
        }
        Err(_) => return Err(RunError::Other),
    }

    let cache_path = match DiskCache::default_path("ghostty") {
        Ok(p) => p,
        Err(_) => {
            eprintln!("Error: unable to determine the cache path.");
            return Ok(1);
        }
    };
    run_inner(&opts, query.as_deref(), DiskCache::new(cache_path))
}

/// Mirrors upstream `runInner`. Writes diagnostics to stderr and the listing
/// to stdout through return values so callers keep control of the streams.
pub fn run_inner(opts: &Options, query: Option<&str>, cache: DiskCache) -> Result<u8, RunError> {
    let action_count = opts.clear as usize
        + opts.add.is_some() as usize
        + opts.remove.is_some() as usize
        + opts.prune.is_some() as usize
        + query.is_some() as usize;
    if action_count > 1 {
        eprintln!(
            "Error: only one of a destination, --clear, --add, --remove, or --prune may be specified."
        );
        return Ok(2);
    }

    if opts.clear {
        return match cache.clear() {
            Ok(()) => Ok(0),
            Err(_) => {
                eprintln!("Error: unable to clear cache '{}'.", cache.path.display());
                Ok(1)
            }
        };
    }

    if let Some(dest) = &opts.add {
        let now = now();
        return match cache.add(dest, "xterm-ghostty", now) {
            Ok(()) => Ok(0),
            Err(disk_cache::Error::InvalidCacheKey) => {
                eprintln!(
                    "Error: invalid destination '{dest}' (expected [user@]hostname[:port])"
                );
                Ok(2)
            }
            Err(_) => {
                eprintln!(
                    "Error: unable to add '{dest}' to cache '{}'.",
                    cache.path.display()
                );
                Ok(1)
            }
        };
    }

    if let Some(dest) = &opts.remove {
        return match cache.remove(dest) {
            Ok(true) => Ok(0),
            Ok(false) => {
                eprintln!("Error: '{dest}' is not in the cache.");
                Ok(1)
            }
            Err(disk_cache::Error::InvalidCacheKey) => {
                eprintln!(
                    "Error: invalid destination '{dest}' (expected [user@]hostname[:port])"
                );
                Ok(2)
            }
            Err(_) => {
                eprintln!(
                    "Error: unable to remove '{dest}' from cache '{}'.",
                    cache.path.display()
                );
                Ok(1)
            }
        };
    }

    if let Some(max_age_ns) = opts.prune {
        let max_age_s = max_age_ns / 1_000_000_000;
        if max_age_s == 0 {
            eprintln!("Error: --prune requires a duration of at least one second.");
            return Ok(2);
        }
        return match cache.prune(max_age_s) {
            Ok(pruned) => {
                println!("Pruned cache entries: {pruned}");
                Ok(0)
            }
            Err(_) => {
                eprintln!("Error: unable to prune cache '{}'.", cache.path.display());
                Ok(1)
            }
        };
    }

    let entries = match cache.list() {
        Ok(e) => e,
        Err(_) => {
            eprintln!("Error: unable to read cache '{}'.", cache.path.display());
            return Ok(1);
        }
    };

    if let Some(q) = query {
        if !DiskCache::is_valid_cache_key(q) {
            eprintln!("Error: invalid destination '{q}' (expected [user@]hostname[:port])");
            return Ok(2);
        }
        let matches: Vec<&Entry> = entries
            .values()
            .filter(|e| matches_query(&e.hostname, q))
            .collect();
        if matches.is_empty() {
            return Ok(1);
        }
        print_entries(&matches);
        return Ok(0);
    }

    let all: Vec<&Entry> = entries.values().collect();
    print_entries(&all);
    Ok(0)
}

fn print_entries(entries: &[&Entry]) {
    let mut items: Vec<&Entry> = entries.to_vec();
    items.sort_by(|a, b| a.hostname.cmp(&b.hostname));
    let widest = items.iter().map(|e| e.hostname.len()).max().unwrap_or(0);
    let n = now();
    for entry in items {
        println!(
            "{}{}{} ({})",
            entry.hostname,
            " ".repeat(widest - entry.hostname.len() + 2),
            format_timestamp(entry.timestamp),
            relative_age(n, entry.timestamp)
        );
    }
}

/// Whether a cache `key` matches a positional `query`.
pub fn matches_query(key: &str, query: &str) -> bool {
    let key_at = key.find('@');
    let query_at = query.find('@');
    if let Some(i) = query_at {
        let Some(j) = key_at else {
            return false;
        };
        if &key[..j] != &query[..i] {
            return false;
        }
    }

    let key_hp = DiskCache::split_host_port(if let Some(i) = key_at {
        &key[i + 1..]
    } else {
        key
    });
    let query_hp = DiskCache::split_host_port(if let Some(i) = query_at {
        &query[i + 1..]
    } else {
        query
    });
    if key_hp.host != query_hp.host {
        return false;
    }
    if query_at.is_none() && query_hp.port.is_none() {
        return true;
    }
    key_hp.port.unwrap_or("22") == query_hp.port.unwrap_or("22")
}

/// Format a Unix timestamp as `YYYY-MM-DDTHH:MM:SSZ`, clamping out-of-range
/// input to `[epoch, 9999-12-31T23:59:59Z]` (upstream `formatTimestamp`).
pub fn format_timestamp(timestamp: i64) -> String {
    let secs = timestamp.clamp(0, 2_534_023_007_99);
    let days = secs / 86_400;
    let secs_of_day = secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        secs_of_day / 3_600,
        (secs_of_day % 3_600) / 60,
        secs_of_day % 60
    )
}

/// Inverse of days-from-civil (Howard Hinnant's algorithm).
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }
    (y, m, d)
}

/// Format the age as a single coarse unit, e.g. "2w ago" (upstream
/// `relativeAge`).
pub fn relative_age(now: i64, timestamp: i64) -> String {
    let age = now.saturating_sub(timestamp).max(0) as u64;
    if age == 0 {
        return "now".to_owned();
    }
    const UNITS: [u64; 6] = [31_536_000, 604_800, 86_400, 3_600, 60, 1];
    const NAMES: [&str; 6] = ["y", "w", "d", "h", "m", "s"];
    let mut idx = UNITS.len() - 1;
    for (i, unit) in UNITS.iter().enumerate() {
        if age >= *unit {
            idx = i;
            break;
        }
    }
    let unit = UNITS[idx];
    let max_age = u64::MAX / 1_000_000_000;
    let rounded = age.min(max_age) / unit * unit;
    let value = rounded / unit;
    format!("{value}{} ago", NAMES[idx])
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    // upstream test: matchesQuery (bare identifier)
    #[test]
    fn matches_query_test() {
        assert!(matches_query("user@example.com", "user@example.com"));
        assert!(!matches_query("root@example.com", "user@example.com"));
        assert!(!matches_query("example.com", "user@example.com"));
        assert!(matches_query("user@example.com", "example.com"));
        assert!(matches_query("root@example.com", "example.com"));
        assert!(matches_query("example.com", "example.com"));
        assert!(!matches_query("user@other.com", "example.com"));
        assert!(matches_query("user@example.com:2222", "example.com"));
        assert!(matches_query("user@[::1]:2222", "::1"));
        assert!(matches_query("user@::1", "::1"));
        assert!(matches_query("user@example.com:2222", "example.com:2222"));
        assert!(matches_query("root@example.com:2222", "example.com:2222"));
        assert!(!matches_query("user@example.com", "example.com:2222"));
        assert!(!matches_query("user@example.com:2223", "example.com:2222"));
        assert!(matches_query("user@[::1]:2222", "[::1]:2222"));
        assert!(matches_query(
            "user@example.com:2222",
            "user@example.com:2222"
        ));
        assert!(!matches_query("user@example.com", "user@example.com:2222"));
        assert!(!matches_query("user@example.com:2222", "user@example.com"));
        assert!(matches_query("user@example.com", "example.com:22"));
        assert!(matches_query("user@example.com", "user@example.com:22"));
        assert!(matches_query("user@example.com:22", "user@example.com"));
        assert!(matches_query("user@[::1]:22", "user@::1"));
        assert!(!matches_query("user@example.com:2222", "example.com:22"));
    }

    // upstream test: formatTimestamp (bare identifier)
    #[test]
    fn format_timestamp_test() {
        assert_eq!(format_timestamp(1_778_021_373), "2026-05-05T22:49:33Z");
        assert_eq!(format_timestamp(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_timestamp(-5), "1970-01-01T00:00:00Z");
        assert_eq!(format_timestamp(i64::MAX), "9999-12-31T23:59:59Z");
    }

    // upstream test: relativeAge (bare identifier)
    #[test]
    fn relative_age_test() {
        let now = 2_000_000_000i64;
        let min = 60i64;
        let hour = 3_600i64;
        let day = 86_400i64;
        assert_eq!(relative_age(now, i64::MAX), "now");
        assert_eq!(relative_age(now, -100), "63y ago");
        assert!(relative_age(i64::MAX, 0).ends_with(" ago"));
        assert_eq!(relative_age(now, now + 100), "now");
        assert_eq!(relative_age(now, now), "now");
        assert_eq!(relative_age(now, now - 30), "30s ago");
        assert_eq!(relative_age(now, now - min), "1m ago");
        assert_eq!(relative_age(now, now - 90), "1m ago");
        assert_eq!(relative_age(now, now - hour), "1h ago");
        assert_eq!(relative_age(now, now - (hour + 30 * min)), "1h ago");
        assert_eq!(relative_age(now, now - day), "1d ago");
        assert_eq!(relative_age(now, now - 19 * day), "2w ago");
    }

    // upstream test: (bare `test { _ = DiskCache; _ = Entry; }`)
    #[test]
    fn ref_decls() {
        let _ = DiskCache::new("x");
        let _ = Entry::parse("h|1|v");
    }

    // upstream test: "runInner rejects multiple actions"
    #[test]
    fn run_inner_rejects_multiple_actions() {
        let cache = DiskCache::new("/nonexistent/ssh_cache");
        let opts = Options {
            add: Some("example.com".into()),
            remove: Some("other.com".into()),
            ..Options::default()
        };
        assert_eq!(run_inner(&opts, None, cache.clone()).unwrap(), 2);

        let opts = Options {
            clear: true,
            ..Options::default()
        };
        assert_eq!(
            run_inner(&opts, Some("example.com"), cache).unwrap(),
            2
        );
    }

    // upstream test: "runInner fails cleanly when the cache is unusable"
    #[test]
    fn run_inner_fails_cleanly_when_the_cache_is_unusable() {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp = std::env::temp_dir().join(format!(
            "phantom-ssh-cache-runinner-{}-{n}",
            std::process::id()
        ));
        let cache_dir = tmp.join("ssh_cache");
        std::fs::create_dir_all(&cache_dir).unwrap();
        let cache = DiskCache::new(cache_dir);

        let opts = [
            Options::default(),
            Options {
                add: Some("example.com".into()),
                ..Options::default()
            },
            Options {
                remove: Some("example.com".into()),
                ..Options::default()
            },
            Options {
                prune: Some(1_000_000_000),
                ..Options::default()
            },
        ];
        for o in &opts {
            assert_eq!(run_inner(o, None, cache.clone()).unwrap(), 1);
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
