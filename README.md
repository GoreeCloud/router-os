# GoreeCloud Router OS

**My network. My infrastructure. My control.**

A planned native, open-source Linux router operating system and unified network controller for secure routing, firewalls, Wi-Fi, switching, VPNs, and resilient infrastructure management.

I am building an independently self-hostable network OS for x86-64 and qualified ARM64 hardware, with a first-party management plane, premium web console, native clients, and safe transactional network configuration. Core routing will not require cloud access, subscriptions or AI.

**Status:** Isolated Alpha.3 development candidate. No bootable image, production networking engine, supported hardware list or release exists yet.

The [Alpha.1 foundation](docs/ALPHA1.md) provides an offline Rust CLI, policy simulation, nftables lab preview and in-memory transaction model. [Alpha.2](docs/ALPHA2.md) adds an offline revision journal and real isolated dual-stack packet parity tests. [Alpha.3](docs/ALPHA3.md) adds interface-bound stateful TCP/UDP lab rules, source-prefix checks and rule counters.

The offline policy impact comparison command evaluates one hypothetical TCP/UDP flow against two validated configurations: `gc-router firewall compare BASE CANDIDATE SRC DST tcp|udp PORT`. It reports both verdicts and reasons and distinguishes newly allowed, newly denied, changed reasons, and unchanged outcomes. It is not a live packet trace, exhaustive equivalence proof, or authorization to apply.

- [Roadmap](docs/ROADMAP.md)
- [Features](docs/FEATURES.md)
- [Objectives](docs/OBJECTIVES.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Design](docs/DESIGN.md)
- [Security](docs/SECURITY.md)
- [Testing and release](docs/TESTING.md)
- [Upstream candidates](docs/OPEN-SOURCE-AUDIT.md)

First-party materials are licensed under [GNU AGPL v3.0](LICENSE). Upstream kernel, firmware and separately licensed components retain their respective terms; no upstream code has been imported. Distribution remains subject to component licensing and security qualification.
