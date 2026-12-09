# Planned features


## Implemented development candidate
See [Alpha.1](ALPHA1.md) for bounded offline configuration, stateless flow simulation, lab nftables preview and in-memory transaction model. See [Alpha.2](ALPHA2.md) for offline persistent revision history, explicit recovery and eight isolated packet parity trials. See [Alpha.3](ALPHA3.md) for interface-bound stateful lab filtering, rule counters and 12 isolated packet trials. All remaining capabilities below are planned; no production network engine or release.
## Network core
IPv4/IPv6 dual-stack, static and BGP/OSPF/IS-IS/RIP/BFD routing, VRF/ECMP, VLAN/VXLAN/bridges, policy routing, PPPoE/DHCP/static/cellular WAN, multi-WAN balancing/failover and SD-WAN. Stateful zone/interface firewall, NAT/PAT/forwarding/reflection, aliases, scheduled/device rules, conflict detection, geo/reputation feeds, rate limits, application-aware policy where classification permits, IDS/IPS and DoS defense.
## Wireless and switching
Wi-Fi 5/6/6E/7 on qualified hardware, WPA2/WPA3/enterprise, multiple SSID/VLAN, mesh, steering/roaming, channel/interference analysis, captive portals and device limits. VLAN switching, STP/RSTP/MSTP, LACP, PoE, port profiles/isolation/mirroring, LLDP and supported device adoption; no promised proprietary control without verified interfaces.
## Services
DHCPv4/v6, reservations, IPv6 RA, IPAM and conflict detection, local records/DDNS, DNSSEC/DoH/DoT/filtering. WireGuard/OpenVPN/IPsec, remote/site-to-site, split tunnels, device routes and kill switches, zero-trust integration. SQM, CAKE/FQ-CoDel, quotas, traffic priorities, limits/schedules, latency/jitter/loss, hardware offload.
## Inventory and enterprise
Discovery, names/icons/tags/groups, confidence, connection history, usage, unknown-device alerts, quarantine, family schedules, trusted/guest/IoT profiles. Traffic flows, conntrack, outage history, hardware and resource metrics, Prometheus, syslog, SNMPv3, OpenTelemetry. Multi-site templates, role delegation, RADIUS/802.1X, HA/fencing/stateful failover, maintenance and firmware management.
## Signature capabilities
- SafeApply: validate, stage, health-check, confirm or roll back network changes.
- Packet Journey: evidence-backed route/NAT/firewall/VPN/DNS decision trace.
- Network Twin: simulated policy and topology; disclose limits.
- Network Timeline: bounded history of changes, outages and connections.
- WAN Intelligence: policy-driven path selection using measured health.
- Device Passport: identity evidence, confidence, randomized MAC handling.
- Network Doctor: deterministic diagnostics and optional AI explanations.
- Network Fabric: independently operating sites, encrypted enrollment, desired/applied state and overrides.
- Policy Studio: visual/advanced editor, precedence and conflict explanations.
- Migration Studio: offline OPNsense/pfSense/OpenWrt imports, unsupported-item and round-trip reports.
## Platforms
Bare metal, VM, ARM64 and qualified consumer boards, rack appliances, switches and APs. Router, firewall, AP, switch, bridge, VPN, controller, VM and recovery modes. Containerized controller only. Self-hosted OS and web first, mobile second, Linux/Windows/macOS desktops in that order, adaptive tablet/foldable, optional Firefox/Chrome, later read-only TV/watch notifications. Optional future GoreeCloud Router/Switch/AP/Mesh Node hardware, no lock-in.
