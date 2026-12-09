use std::{fs, process::Command};
fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_gc-router"))
}
#[test]
fn validate_and_simulate() {
    let v = cli()
        .args(["config", "validate", "examples/lab.conf"])
        .output()
        .unwrap();
    assert!(v.status.success());
    assert!(String::from_utf8(v.stdout)
        .unwrap()
        .contains("3 zones, 6 subnets, 3 rules"));
    for (dst, port, expected) in [
        ("198.51.100.1", "443", "allow: rule:web"),
        ("198.51.100.1", "80", "deny: default-deny"),
    ] {
        let r = cli()
            .args([
                "firewall",
                "simulate",
                "examples/lab.conf",
                "192.0.2.1",
                dst,
                "tcp",
                port,
            ])
            .output()
            .unwrap();
        assert!(r.status.success());
        assert!(String::from_utf8(r.stdout).unwrap().contains(expected));
    }
}
#[test]
fn rejects_live_apply_and_invalid_path() {
    assert!(!cli()
        .args(["config", "apply", "examples/lab.conf"])
        .output()
        .unwrap()
        .status
        .success());
    assert!(!cli()
        .args(["config", "validate", "."])
        .output()
        .unwrap()
        .status
        .success());
    assert!(!cli()
        .args(["config", "validate", "/dev/null"])
        .output()
        .unwrap()
        .status
        .success());
    let out = cli()
        .args(["config", "plan", "examples/lab.conf", "examples/lab.conf"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout)
        .unwrap()
        .contains("rules_changed: false"));
}
#[test]
fn rejects_invalid_utf8_and_oversize() {
    let dir = std::env::temp_dir().join(format!("gc-router-cli-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let f = dir.join("invalid.conf");
    for bytes in [vec![255], vec![b' '; gc_router::MAX_INPUT + 1]] {
        fs::write(&f, bytes).unwrap();
        assert!(!cli()
            .args(["config", "validate"])
            .arg(&f)
            .output()
            .unwrap()
            .status
            .success());
    }
    fs::remove_file(&f).unwrap();
    fs::remove_dir(&dir).unwrap();
}
