use gc_router::*;
use std::time::{Duration, Instant};
const BASE: &str = include_str!("../examples/lab.conf");
fn base() -> Config {
    Config::parse(BASE).unwrap()
}
fn candidate() -> Config {
    Config::parse(&BASE.replace("tcp 443 allow", "tcp 443 deny")).unwrap()
}
fn decision(c: &Config, s: &str, d: &str, p: Protocol, port: u16) -> Action {
    c.simulate(s.parse().unwrap(), d.parse().unwrap(), p, port)
        .action
}
#[test]
fn parses_dual_stack() {
    assert_eq!(base().counts(), (3, 6, 3));
}
#[test]
fn rules_and_default_deny() {
    let c = base();
    assert_eq!(
        decision(&c, "192.0.2.1", "198.51.100.1", Protocol::Tcp, 443),
        Action::Allow
    );
    assert_eq!(
        decision(&c, "2001:db8:1::1", "2001:db8:3::1", Protocol::Tcp, 443),
        Action::Allow
    );
    assert_eq!(
        decision(&c, "192.0.2.129", "192.0.2.1", Protocol::Tcp, 443),
        Action::Deny
    );
    assert_eq!(
        decision(&c, "192.0.2.129", "198.51.100.1", Protocol::Udp, 53),
        Action::Allow
    );
    assert_eq!(
        decision(&c, "192.0.2.1", "198.51.100.1", Protocol::Udp, 443),
        Action::Deny
    );
    assert_eq!(
        decision(&c, "203.0.113.1", "198.51.100.1", Protocol::Tcp, 443),
        Action::Deny
    );
    assert_eq!(
        decision(&c, "192.0.2.1", "2001:db8:3::1", Protocol::Tcp, 443),
        Action::Deny
    );
    assert_eq!(
        decision(&c, "192.0.2.1", "198.51.100.1", Protocol::Tcp, 0),
        Action::Deny
    );
}
#[test]
fn bad_configs() {
    for s in [
        "",
        "version 2",
        "version 1\nzone trusted trusted",
        "version 1\nzone trusted trusted\nsubnet trusted 192.0.2.3/24",
        "version 1\nzone trusted trusted\nsubnet trusted ::ffff:192.0.2.0/120",
        "version 1\nzone bad\" trusted",
        "version 1\nzone a trusted\nsubnet a ::/129",
        "version 1\nzone a trusted\nsubnet a 0.0.0.0/0\nsubnet a 192.0.2.0/24",
    ] {
        assert!(Config::parse(s).is_err(), "{s}")
    }
    for s in [
        "zone guest guest",
        "subnet guest 192.0.2.0/24",
        "rule x ghost trusted tcp 80 allow",
        "rule isolate guest external tcp 80 allow",
        "rule x guest trusted tcp 80 allow",
        "rule x trusted external any 80 allow",
        "rule x trusted external tcp 0 allow",
        "rule x trusted external tcp 65536 allow",
        "rule x trusted external tcp 22 accept",
        "unknown value",
    ] {
        assert!(Config::parse(&format!("{BASE}\n{s}")).is_err(), "{s}")
    }
    assert!(Config::parse(&" ".repeat(MAX_INPUT + 1)).is_err());
}
#[test]
fn no_common_family() {
    assert!(Config::parse("version 1\nzone a trusted\nzone b guest\nsubnet a 192.0.2.0/24\nsubnet b 2001:db8::/64\nrule r a b tcp 80 allow").is_err());
}
#[test]
fn nft_preview_is_bounded_and_typed() {
    let s = base().nft_preview().unwrap();
    assert!(s.contains("policy drop"));
    assert!(s.contains("ip6 saddr 2001:db8:1::/64 ip6 daddr 2001:db8:3::/64 tcp dport 443 accept"));
    assert!(
        s.contains("ip saddr 192.0.2.128/25 ip daddr 192.0.2.0/25 meta l4proto { tcp, udp } drop")
    );
    assert!(!s.contains("flush ruleset"));
    assert_eq!(s, base().nft_preview().unwrap());
}
#[test]
fn diff_tracks_order_and_changes() {
    assert!(diff(&base(), &candidate()).rules_changed);
    assert!(!diff(&base(), &base()).rules_changed);
}
#[test]
fn safeapply_confirm() {
    let mut e = Engine::new(base());
    let n = Instant::now();
    let p = e.plan(candidate()).unwrap();
    let t = e.stage(p, n, Duration::from_secs(5)).unwrap();
    assert_eq!(e.current(), &candidate());
    assert_eq!(e.tick(n).unwrap(), Outcome::Waiting);
    assert!(e.confirm(t + 1, n, true).is_err());
    assert_eq!(e.confirm(t, n, true).unwrap(), Outcome::Confirmed);
    assert_eq!(e.tick(n).unwrap(), Outcome::Idle);
    assert!(e.confirm(t, n, true).is_err());
}
#[test]
fn timeout_and_stale_plan() {
    let mut e = Engine::new(base());
    let n = Instant::now();
    let p = e.plan(candidate()).unwrap();
    let stale = e.plan(candidate()).unwrap();
    let t = e.stage(p, n, Duration::from_secs(5)).unwrap();
    assert!(e.plan(base()).is_err());
    assert_eq!(
        e.confirm(t, n + Duration::from_secs(5), true).unwrap(),
        Outcome::RolledBack
    );
    assert_eq!(e.current(), &base());
    assert_eq!(e.generation(), 2);
    assert!(e.stage(stale, n, Duration::from_secs(5)).is_err());
}
#[test]
fn failed_health_and_clock() {
    let mut e = Engine::new(base());
    let n = Instant::now();
    let p = e.plan(candidate()).unwrap();
    let t = e.stage(p, n, Duration::from_secs(5)).unwrap();
    assert!(e.tick(n - Duration::from_secs(1)).is_err());
    assert_eq!(e.confirm(t, n, false).unwrap(), Outcome::RolledBack);
    assert_eq!(e.current(), &base());
}
#[test]
fn invalid_timeout_no_mutation() {
    let mut e = Engine::new(base());
    let n = Instant::now();
    for d in [Duration::ZERO, Duration::from_secs(301)] {
        let p = e.plan(candidate()).unwrap();
        assert!(e.stage(p, n, d).is_err());
        assert_eq!(e.generation(), 0);
        assert_eq!(e.current(), &base());
    }
    assert!(e.plan(base()).is_err());
}
#[test]
fn plan_base_mismatch() {
    let e = Engine::new(base());
    let p = e.plan(candidate()).unwrap();
    let mut other = Engine::new(candidate());
    assert!(other
        .stage(p, Instant::now(), Duration::from_secs(1))
        .is_err());
}
#[test]
fn bounded_parser_corpus() {
    let bytes = BASE.as_bytes();
    for i in 0..bytes.len() {
        for b in [0, 10, 34, 35, 127, 255] {
            let mut copy = bytes.to_vec();
            copy[i] = b;
            if let Ok(s) = std::str::from_utf8(&copy) {
                let _ = Config::parse(s);
            }
        }
    }
}

#[test]
fn identical_engine_cannot_accept_foreign_plan() {
    let a = Engine::new(base());
    let p = a.plan(candidate()).unwrap();
    let mut b = Engine::new(base());
    assert!(b.stage(p, Instant::now(), Duration::from_secs(1)).is_err());
    assert_eq!(b.generation(), 0);
}
#[test]
fn observed_clock_cannot_move_backward() {
    let mut e = Engine::new(base());
    let n = Instant::now();
    let t = e
        .stage(e.plan(candidate()).unwrap(), n, Duration::from_secs(5))
        .unwrap();
    assert_eq!(
        e.tick(n + Duration::from_secs(3)).unwrap(),
        Outcome::Waiting
    );
    assert!(e.confirm(t, n + Duration::from_secs(2), true).is_err());
    assert_eq!(
        e.tick(n + Duration::from_secs(5)).unwrap(),
        Outcome::RolledBack
    );
}
#[test]
fn expansion_budget() {
    let mut text = String::from("version 1\nzone a trusted\nzone b guest\n");
    for i in 0..64 {
        text.push_str(&format!(
            "subnet a 192.0.2.{i}/32\nsubnet b 198.51.100.{i}/32\n"
        ));
    }
    text.push_str("rule first a b tcp 80 allow\nrule second a b tcp 443 allow\n");
    assert!(Config::parse(&text).unwrap().nft_preview().is_err());
}
