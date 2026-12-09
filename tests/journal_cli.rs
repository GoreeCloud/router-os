use std::{fs, process::Command};
const BASE: &str = include_str!("../examples/lab.conf");
fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_gc-router"))
}
#[test]
fn journal_cli_committed_policy_survives_separate_processes() {
    let dir = std::env::temp_dir().join(format!("router-journal-cli-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let j = dir.join("journal");
    let c = dir.join("candidate.conf");
    fs::write(&c, BASE.replace("tcp 443 allow", "tcp 443 deny")).unwrap();
    let j = j.to_str().unwrap();
    let c = c.to_str().unwrap();
    let call = |args: &[&str], expected: &str| {
        let r = cli().args(args).output().unwrap();
        assert!(r.status.success(), "{:?}", r);
        assert!(String::from_utf8(r.stdout).unwrap().contains(expected));
    };
    call(
        &["journal", "init", j, "examples/lab.conf"],
        "revision=0 pending=false",
    );
    call(&["journal", "stage", j, "0", c], "revision=1 pending=true");
    call(
        &[
            "journal",
            "simulate",
            j,
            "192.0.2.1",
            "198.51.100.1",
            "tcp",
            "443",
        ],
        "allow: rule:web",
    );
    assert!(!cli()
        .args(["journal", "confirm", j, "1"])
        .output()
        .unwrap()
        .status
        .success());
    call(&["journal", "recover", j, "1"], "revision=2 pending=false");
    call(&["journal", "stage", j, "2", c], "revision=3 pending=true");
    call(
        &["journal", "confirm", j, "3", "--offline-confirm"],
        "revision=4 pending=false",
    );
    call(
        &[
            "journal",
            "simulate",
            j,
            "192.0.2.1",
            "198.51.100.1",
            "tcp",
            "443",
        ],
        "deny: rule:web",
    );
    fs::remove_dir_all(dir).unwrap();
}
