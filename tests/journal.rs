use gc_router::{journal, Config};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Barrier},
    thread,
};
const BASE: &str = include_str!("../examples/lab.conf");
fn changed() -> String {
    BASE.replace("tcp 443 allow", "tcp 443 deny")
}
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "router-journal-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn journal(&self) -> PathBuf {
        self.0.join("journal")
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn reopen_recover() {
    let t = Temp::new();
    let p = t.journal();
    assert_eq!(journal::init(&p, BASE).unwrap().revision, 0);
    journal::stage(&p, 0, &changed()).unwrap();
    let s = journal::load(&p).unwrap();
    assert_eq!(s.committed, Config::parse(BASE).unwrap());
    assert_eq!(s.pending, Some(Config::parse(&changed()).unwrap()));
    let r = journal::finish(&p, 1, false).unwrap();
    assert_eq!(r.revision, 2);
    assert!(r.pending.is_none());
    assert_eq!(
        journal::load(&p).unwrap().committed,
        Config::parse(BASE).unwrap()
    );
}
#[test]
fn confirm_and_stale() {
    let t = Temp::new();
    let p = t.journal();
    journal::init(&p, BASE).unwrap();
    assert!(journal::init(&p, BASE).is_err());
    assert!(journal::stage(&p, 1, &changed()).is_err());
    assert!(journal::stage(&p, 0, BASE).is_err());
    journal::stage(&p, 0, &changed()).unwrap();
    assert!(journal::stage(&p, 1, BASE).is_err());
    assert!(journal::finish(&p, 0, true).is_err());
    let s = journal::finish(&p, 1, true).unwrap();
    assert_eq!(s.committed, Config::parse(&changed()).unwrap());
    assert!(s.pending.is_none());
    assert!(journal::finish(&p, 2, true).is_err());
}
#[test]
fn concurrent_writers_only_one_wins() {
    let t = Temp::new();
    let p = t.journal();
    journal::init(&p, BASE).unwrap();
    let barrier = Arc::new(Barrier::new(3));
    let handles: Vec<_> = (0..2)
        .map(|_| {
            let p = p.clone();
            let b = barrier.clone();
            thread::spawn(move || {
                b.wait();
                journal::stage(&p, 0, &changed()).is_ok()
            })
        })
        .collect();
    barrier.wait();
    let wins = handles
        .into_iter()
        .map(|h| h.join().unwrap() as u8)
        .sum::<u8>();
    assert_eq!(wins, 1);
    assert_eq!(journal::load(&p).unwrap().revision, 1);
}
#[test]
fn abandoned_prepare_is_not_visible() {
    let t = Temp::new();
    let p = t.journal();
    journal::init(&p, BASE).unwrap();
    fs::write(p.join(".prepare-crashed"), "stage\ntruncated").unwrap();
    assert_eq!(journal::load(&p).unwrap().revision, 0);
    journal::stage(&p, 0, &changed()).unwrap();
    assert_eq!(journal::load(&p).unwrap().revision, 1);
}
#[test]
fn gap_fails_closed() {
    let t = Temp::new();
    let p = t.journal();
    journal::init(&p, BASE).unwrap();
    journal::stage(&p, 0, &changed()).unwrap();
    journal::finish(&p, 1, false).unwrap();
    fs::remove_file(p.join("0000000000000001.record")).unwrap();
    assert!(journal::load(&p).is_err());
}
#[test]
fn malformed_transition_fails_closed() {
    let t = Temp::new();
    let p = t.journal();
    journal::init(&p, BASE).unwrap();
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(p.join("0000000000000001.record"))
        .unwrap()
        .write_all(b"confirm\n")
        .unwrap();
    assert!(journal::load(&p).is_err());
}
#[test]
fn rejects_nonprivate_and_symlink() {
    let t = Temp::new();
    let p = t.journal();
    journal::init(&p, BASE).unwrap();
    let link = t.0.join("link");
    std::os::unix::fs::symlink(&p, &link).unwrap();
    assert!(journal::load(&link).is_err());
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(journal::load(&p).is_err());
}
