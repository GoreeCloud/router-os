# Alpha.3 — Interface-bound stateful TCP/UDP lab

I extend the offline Rust policy compiler with an explicitly bound stateful preview, preserving the existing stateless compiler and offline journal. This is a development candidate; never load these rules on a live/shared network namespace.

## Binding contract
Each configured zone must have exactly one distinct interface name. The separate binding file uses bind ZONE IFACE lines. Interface names are 1–15 ASCII alphanumeric, underscore or hyphen characters; loopback, missing/duplicate zones and reused interfaces are rejected. This is a lab mapping, not hardware discovery, persistent device identity or interface lifecycle enforcement.

The generated inet table first validates ingress/source subnet and egress/destination subnet against the bindings in separate chains; mismatch drops have counters. It drops IPv4-mapped IPv6 addresses, invalid connection state and destination port zero. New TCP requires an initial SYN; new UDP follows ordered policy. An allowed new flow receives a reserved lab-only conntrack mark; established TCP/UDP is allowed only with that mark and successful interface/address admission. Explicit deny and default deny have counters. Related/ICMP traffic, NAT, input/output protection, VLANs, dynamic interfaces, asymmetric routing, fragment policy and connection helpers are not qualified. A fixed conntrack mark is used exclusively in a fresh isolated lab namespace, not for live policy transitions; old admitted sessions could persist if a policy is replaced. No live apply, update or conntrack flush is implemented. Source-prefix checks prevent cross-zone source spoofing in this fixture, not spoofing within an assigned subnet or all address abuse.

Counters are per expanded rule, not persistent aggregate metrics. Rule comments and the test's nftables JSON counter aggregation attribute observed allow/drop paths; no live telemetry or full packet trace. The offline simulate-new command only evaluates binding and new-flow policy; it does not emulate TCP flags, kernel conntrack, actual interfaces or established traffic.

## CLI
```sh
gc-router firewall stateful-preview examples/stateful.conf examples/stateful.bind
gc-router firewall simulate-new examples/stateful.conf examples/stateful.bind ra rb 192.0.2.2 198.51.100.2 tcp 4430
```

## Tests
Run cargo +1.85.0 fmt --all -- --check; cargo +1.85.0 clippy --locked --offline --all-targets -- -D warnings; cargo +1.85.0 test --locked --offline; cargo +1.85.0 build --locked --offline. Linux lab only: PYTHONDONTWRITEBYTECODE=1 python3 tests/stateful_parity.py. Uses existing rootless lab helpers, fresh router and two endpoint namespaces, veth, documentation addresses, iproute2, Python and nftables. No root on host. Tests 12 IPv4/IPv6 cases: TCP/UDP request and reply, explicit deny, default deny, unsolicited reverse TCP, spoofed ingress. Counters must increase for expected rule or drop reason; allowed trials also increment established counter. Reverse-path filter disabled only within the lab router to independently exercise the generated ingress guard. Hosted CI runs Rust tests; namespace trials are local evidence. Existing stateless fixture remains supported. No official release.

Next gates: journal integrity and crash fault injection, trusted live recovery coordinator, interface discovery, related/ICMP policy, ruleset replacement and conntrack transition semantics, bootable appliance, authenticated API and console.
