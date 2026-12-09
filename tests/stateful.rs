use gc_router::{stateful::BoundPolicy, Action, Config, Protocol};
const CONF: &str = include_str!("../examples/stateful.conf");
const BIND: &str = include_str!("../examples/stateful.bind");
#[test]
fn rejects_invalid_bindings() {
    let c = Config::parse(CONF).unwrap();
    for s in [
        "",
        "bind trusted ra",
        "bind trusted ra\nbind external ra",
        "bind trusted ra\nbind ghost rb",
        "bind trusted lo\nbind external rb",
        "bind trusted ra\"\nbind external rb",
        "bind trusted 1234567890123456\nbind external rb",
        "bind trusted ra\nbind trusted rb\nbind external rc",
    ] {
        assert!(BoundPolicy::parse(&c, s).is_err(), "{s}")
    }
}
#[test]
fn new_flow_requires_matching_interfaces() {
    let c = Config::parse(CONF).unwrap();
    let b = BoundPolicy::parse(&c, BIND).unwrap();
    for (src, dst) in [
        ("192.0.2.2", "198.51.100.2"),
        ("2001:db8:1::2", "2001:db8:2::2"),
    ] {
        let s = src.parse().unwrap();
        let d = dst.parse().unwrap();
        assert_eq!(
            b.simulate_new("ra", "rb", s, d, Protocol::Tcp, 4430).action,
            Action::Allow
        );
        assert_eq!(
            b.simulate_new("rb", "ra", s, d, Protocol::Tcp, 4430).reason,
            "interface-address-mismatch"
        );
        assert_eq!(
            b.simulate_new("ra", "ra", s, d, Protocol::Tcp, 4430).action,
            Action::Deny
        );
        assert_eq!(
            b.simulate_new("ra", "rb", s, d, Protocol::Tcp, 4431).action,
            Action::Deny
        );
        assert_eq!(
            b.simulate_new("rb", "ra", d, s, Protocol::Tcp, 4430).action,
            Action::Deny
        );
    }
}
#[test]
fn preview_has_admission_before_established_and_new_rules() {
    let c = Config::parse(CONF).unwrap();
    let b = BoundPolicy::parse(&c, BIND).unwrap();
    let n = b.preview().unwrap();
    assert!(n.find("jump ingress").unwrap() < n.find("ct state established").unwrap());
    assert!(n.find("jump egress").unwrap() < n.find("ct state established").unwrap());
    assert!(n.contains("ct state established ct mark 0x47524301"));
    assert!(n.contains("ct state new iifname \"ra\" oifname \"rb\""));
    assert!(n.contains("tcp flags & (fin | syn | rst | ack) == syn"));
    assert!(n.contains("counter drop comment \"default-deny\""));
    assert!(!n.contains("ct state related"));
    assert!(!n.contains("flush ruleset"));
    assert_eq!(n, b.preview().unwrap());
}
