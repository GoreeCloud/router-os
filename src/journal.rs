//! Offline, append-only configuration journal. No kernel changes.
use crate::{Config, Error, MAX_INPUT};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
type Result<T> = std::result::Result<T, Error>;
const MAX_RECORDS: u64 = 256;
static TEMP: AtomicU64 = AtomicU64::new(0);
fn error(s: impl Into<String>) -> Error {
    Error(s.into())
}
fn io(e: std::io::Error) -> Error {
    error(e.to_string())
}
fn record_path(dir: &Path, seq: u64) -> PathBuf {
    dir.join(format!("{seq:016}.record"))
}
fn check_dir(dir: &Path) -> Result<()> {
    let m = fs::symlink_metadata(dir).map_err(io)?;
    if !m.is_dir() || m.permissions().mode() & 0o077 != 0 {
        return Err(error(
            "journal must be a private nonsymlink directory (0700)",
        ));
    }
    Ok(())
}
#[derive(Debug)]
pub struct Snapshot {
    pub revision: u64,
    pub committed: Config,
    pub pending: Option<Config>,
}
fn decode(bytes: &[u8]) -> Result<(&str, &str)> {
    let s = std::str::from_utf8(bytes).map_err(|_| error("invalid journal UTF-8"))?;
    s.split_once('\n')
        .ok_or_else(|| error("invalid journal framing"))
}
fn read_record(path: &Path) -> Result<Vec<u8>> {
    let m = fs::symlink_metadata(path).map_err(io)?;
    if !m.is_file() || m.permissions().mode() & 0o077 != 0 {
        return Err(error("invalid journal record type or permissions"));
    }
    let mut b = Vec::new();
    File::open(path)
        .map_err(io)?
        .take((MAX_INPUT + 65) as u64)
        .read_to_end(&mut b)
        .map_err(io)?;
    if b.len() > MAX_INPUT + 64 {
        return Err(error("journal record too large"));
    }
    Ok(b)
}
fn sync_dir(dir: &Path) -> Result<()> {
    File::open(dir).map_err(io)?.sync_all().map_err(io)
}
/// Publish exactly one new immutable record. A concurrent writer cannot replace it.
/// An error after publication has an ambiguous outcome: reopen and inspect, never blindly retry.
fn publish(dir: &Path, seq: u64, op: &str, body: &str) -> Result<()> {
    if seq >= MAX_RECORDS {
        return Err(error(
            "journal capacity reached; export and migrate offline",
        ));
    }
    let bytes = format!("{op}\n{body}");
    let mut chosen = None;
    for _ in 0..32 {
        let n = TEMP.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!(".prepare-{}-{n}", std::process::id()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
        {
            Ok(f) => {
                chosen = Some((path, f));
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(io(e)),
        }
    }
    let (tmp, mut f) = chosen.ok_or_else(|| error("temporary record allocation failed"))?;
    let result = (|| {
        f.write_all(bytes.as_bytes()).map_err(io)?;
        f.sync_all().map_err(io)?;
        fs::hard_link(&tmp, record_path(dir, seq)).map_err(|e| {
            error(format!(
                "record publication failed (reopen before retry): {e}"
            ))
        })?;
        sync_dir(dir)
            .map_err(|e| error(format!("publication durability uncertain; reopen: {e}")))?;
        Ok(())
    })();
    drop(f);
    // Only remove this invocation's own temporary file. Published inode remains linked.
    let _ = fs::remove_file(&tmp);
    result
}
/// Initialize a new owner-private journal directory. Never overwrite an existing one.
pub fn init(dir: &Path, text: &str) -> Result<Snapshot> {
    Config::parse(text)?;
    fs::DirBuilder::new().mode(0o700).create(dir).map_err(io)?;
    publish(dir, 0, "init", text)?;
    sync_dir(
        dir.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new(".")),
    )?;
    readback(dir, 0)
}
/// Replay a bounded contiguous sequence; reject gaps, malformed transitions and unexpected entries.
pub fn load(dir: &Path) -> Result<Snapshot> {
    check_dir(dir)?;
    let mut seqs = Vec::new();
    let mut count = 0usize;
    for entry in fs::read_dir(dir).map_err(io)? {
        count += 1;
        if count > 1024 {
            return Err(error("journal directory entry limit"));
        }
        let e = entry.map_err(io)?;
        let name = e.file_name();
        let name = name
            .to_str()
            .ok_or_else(|| error("invalid journal filename"))?;
        if name.starts_with(".prepare-") {
            continue;
        }
        let n = name
            .strip_suffix(".record")
            .ok_or_else(|| error("unexpected journal entry"))?;
        let seq: u64 = n.parse().map_err(|_| error("invalid record sequence"))?;
        if n != format!("{seq:016}") || seq >= MAX_RECORDS {
            return Err(error("invalid record sequence"));
        }
        seqs.push(seq);
    }
    seqs.sort_unstable();
    if seqs.is_empty() {
        return Err(error("journal has no initialization record"));
    }
    let mut state: Option<Snapshot> = None;
    for (i, seq) in seqs.into_iter().enumerate() {
        if seq != i as u64 {
            return Err(error("journal sequence gap"));
        }
        let b = read_record(&record_path(dir, seq))?;
        let (op, body) = decode(&b)?;
        match (op, state.as_mut()) {
            ("init", None) => {
                state = Some(Snapshot {
                    revision: seq,
                    committed: Config::parse(body)?,
                    pending: None,
                })
            }
            ("stage", Some(s)) if s.pending.is_none() => {
                let c = Config::parse(body)?;
                if c == s.committed {
                    return Err(error("no-op stage record"));
                }
                s.pending = Some(c);
                s.revision = seq;
            }
            ("confirm", Some(s)) if body.is_empty() && s.pending.is_some() => {
                s.committed = s.pending.take().expect("checked");
                s.revision = seq;
            }
            ("recover", Some(s)) if body.is_empty() && s.pending.is_some() => {
                s.pending = None;
                s.revision = seq;
            }
            _ => return Err(error("invalid journal transition")),
        }
    }
    state.ok_or_else(|| error("missing journal initialization"))
}
fn readback(dir: &Path, expected: u64) -> Result<Snapshot> {
    let s = load(dir).map_err(|e| error(format!("publication readback uncertain; reopen: {e}")))?;
    if s.revision != expected {
        return Err(error(
            "journal advanced after publication; reopen before retry",
        ));
    }
    Ok(s)
}
fn checked(dir: &Path, expected: u64) -> Result<Snapshot> {
    let s = load(dir)?;
    if s.revision != expected {
        return Err(error("stale journal revision"));
    }
    Ok(s)
}
/// Prepare candidate without activating it. Explicit recovery discards unconfirmed state.
pub fn stage(dir: &Path, expected: u64, text: &str) -> Result<Snapshot> {
    let s = checked(dir, expected)?;
    let c = Config::parse(text)?;
    if s.pending.is_some() || c == s.committed {
        return Err(error("pending transaction or no change"));
    }
    // Reserve room for confirm/recover.
    if expected + 2 >= MAX_RECORDS {
        return Err(error("insufficient capacity for recovery"));
    }
    publish(dir, expected + 1, "stage", text)?;
    readback(dir, expected + 1)
}
pub fn finish(dir: &Path, expected: u64, confirm: bool) -> Result<Snapshot> {
    let s = checked(dir, expected)?;
    if s.pending.is_none() {
        return Err(error("no pending transaction"));
    }
    publish(
        dir,
        expected + 1,
        if confirm { "confirm" } else { "recover" },
        "",
    )?;
    readback(dir, expected + 1)
}
