# Alpha.2 — Offline durable configuration history and packet parity

I extend the first-party, dependency-free Rust foundation with an append-only, revision-bound offline journal. This is a development candidate, not a router OS image or live firewall manager.

## Journal model

The journal is a newly created owner-private directory on a trusted local Linux filesystem. Each numbered record contains one operation and validated configuration text where applicable. Initialization starts revision 0; stage leaves the committed policy unchanged; confirm explicitly replaces committed policy; recover discards a pending candidate. A staged candidate remains visible after process exit but is never used by committed-policy simulation. Reopen and recover explicitly; there is no automatic timeout, trusted health probe, or persistent real-network apply. The original Alpha.1 in-memory deadline model is independent.

Publication: exclusive temporary file (0600), data fsync, hard link to the next sequence filename (no overwrite), directory fsync, then remove only the invocation's own temporary file. Init also syncs the parent. Competing writers targeting the same revision cannot overwrite the winner. Reopen after ambiguous I/O errors rather than retrying. Readback checks the expected resulting revision; another writer advancing it is reported as ambiguous. Replay bounds 256 records, 1024 directory entries, and configuration size; reserve space for a finish operation. Reject sequence gaps, malformed transitions, invalid configuration and unsafe file types/permissions. Abandoned prepare files are ignored, not automatically deleted.

The journal is not a tamper-evident or authenticated store: no cryptographic checksums, encryption, compaction, secure path traversal, cross-directory identity or adversarial same-user filesystem protection. Valid-looking modifications or removal of trailing records are not detected. Trust directory ancestry and local filesystem; never use an NFS/WebDAV journal or run as privileged service. Actual power-loss, disk failure and full durability qualification remain outstanding. Record limit reached requires an independently designed export/migration procedure; none is supplied here.

## CLI examples (offline local files only)

```sh
gc-router journal init ./local-lab-journal examples/lab.conf
gc-router journal status ./local-lab-journal
gc-router journal stage ./local-lab-journal 0 candidate.conf
gc-router journal simulate ./local-lab-journal 192.0.2.1 198.51.100.1 tcp 443
gc-router journal recover ./local-lab-journal 1
# OR, instead of recovery, explicitly confirm revision 1:
gc-router journal confirm ./local-lab-journal 1 --offline-confirm
```

## Packet parity lab

tests/packet_parity.py invokes an outer rootless user/network namespace and two independent endpoint namespaces, creates veth links and synthetic documentation-prefix addresses, sets forwarding only inside the router namespace, loads only its lab table, then compares TCP/UDP payload delivery against the offline simulator. IPv4 and IPv6 each test an allowed and a denied TCP and UDP flow. A fixture explicitly permits reverse TCP traffic for handshake; this is **stateless** parity, not conntrack or stateful firewall qualification. Default-deny cases observe timeout, not an attributed kernel drop trace. No production interface, route, ruleset, forwarding or packet traffic. Requires Linux, Python 3, iproute2, nftables, unshare and nsenter. Local invocation: cargo +1.85.0 build --locked --offline; python3 tests/packet_parity.py. Hosted CI runs Rust tests, not the privileged namespace fixture.

## Next gates

Stateful policy with explicit interface binding and anti-spoofing, reliable rule counters and packet trace attribution, durable journal integrity and crash fault injection, trusted recovery coordinator, bootable image, management API and console. No official release or deployment.
