# Alpha.1 — Offline policy foundation

I establish an isolated Rust control-plane foundation. This is a development candidate, not a bootable router, production firewall or released artifact.

## Interface and guarantees

- Dependency-free Rust 1.85.0 binary/library; unsafe Rust forbidden. Bounded UTF-8 version-1 line schema; maximum 65,536 bytes, 32 zones, 128 subnets and 256 ordered rules. Canonical IPv4/IPv6 CIDRs; reject overlaps, duplicates, missing references, invalid ports/protocols and fully shadowed single-rule cases. Zone roles are labels, not enforcement guarantees. Config has no secrets.
- Deterministic first-match, stateless forwarded TCP/UDP model, default-deny unknown addresses and unmatched flows. A decision reports the rule identifier or reason. No stateful connections, ICMP, NAT, interfaces, anti-spoofing, route discovery, fragments, packet parsing or management protection. Never treat this as a real packet trace.
- An nftables text preview expands same-family subnet pairs, bounds expansion at 4,096 rules, uses validated names and addresses, emits a separate lab table with default-drop forward chain. No shell execution or network mutation from Rust. **Never load the preview in a live or shared namespace**; it could drop forwarded traffic. A rootless namespace fixture checks, loads, reads back and removes only its own lab table. Packet forwarding parity has not yet been proven.
- SafeApply model: per-instance immutable plan with exact base and generation, rejects foreign/stale/no-op plans, single pending change, staged candidate, monotonic simulated clock, bounded deadline, explicit token and trusted health outcome, timeout/failure rollback and generation advance. This is memory only; caller drives tick, no durable journal, independent probe, timer daemon, auth, IPC or real network changes. Token is not an authentication secret; no crash recovery.
- Local offline CLI reads bounded regular files, rejects symlinks and special files at initial inspection; not a privileged or adversarial filesystem boundary.

## Commands
```sh
cargo run --locked --offline -- version
cargo run --locked --offline -- config validate examples/lab.conf
cargo run --locked --offline -- config plan examples/lab.conf examples/lab.conf
cargo run --locked --offline -- firewall simulate examples/lab.conf 192.0.2.1 198.51.100.1 tcp 443
cargo run --locked --offline -- firewall preview examples/lab.conf
```

Schema: first directive version 1; zone NAME ROLE; subnet ZONE CIDR; rule ID SOURCE DESTINATION tcp|udp|any PORT|* allow|deny. Zone must precede references; specific port requires tcp/udp. Names lowercase letters/digits/hyphens. See synthetic example. No config apply command.

## Qualification

Run cargo +1.85.0 fmt --all -- --check, cargo +1.85.0 clippy --locked --offline --all-targets -- -D warnings, cargo +1.85.0 test --locked --offline, cargo +1.85.0 build --locked --offline. Optional tests/nft_namespace.sh requires Linux, rootless user/network namespaces and nftables. It fails closed if isolation cannot be demonstrated. No sudo, package installation or production networking. On the development host, nftables 1.0.9-1ubuntu0.2 and kernel 7.0.0-44-generic are the specific observed environment; upstream interface references are https://wiki.nftables.org/wiki-nftables/index.php/Configuring_chains and https://manpages.ubuntu.com/manpages/jammy/man8/nft.8.html. Installed copyright metadata identifies GPL-2 and GPL-2+ files; we invoke the separate external executable in the test, never link or import its source. Full upstream source/revision, security and distribution qualification remains open. Rust toolchain pin is a reproducibility baseline, not a current-security or final shipping approval.

Next gates: interface-aware observed state, stateful policy and packet fixtures in isolated namespaces/VM, durable journal/recovery, signed Buildroot images, actual privileged agent with authorization, premium web console, MIPS. No production install or Alpha release.
