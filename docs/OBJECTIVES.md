# Competitive objectives


I target OPNsense/pfSense firewall and routing depth, OpenWrt hardware breadth, UniFi device/topology UX, Omada multi-site management, VyOS configuration-driven routing, MikroTik RouterOS breadth and Firewalla approachable controls. Superiority is an objective, not measured.
Prior plan identifies reported friction: update lockout/recovery, incomplete rule export/migration, edition/filesystem-dependent boot rollback, wireless hardware path changes, inaccurate topology, adoption VLAN/connectivity failures and controller offline issues. Original complaint links and precise revisions have not been independently recovered in this documentation turn; treat as regression hypotheses, not established universal defects.
I require A/B recovery and independent SafeApply, schema round-trip tests, persistent hardware identities, confidence-backed topology, adoption preflight and controller-independent forwarding. Reproduce specific failure cases; compare equivalent hardware/configuration and publish limits and negative results.

## December 13, 2026 — Expanded competitive requirements
I retain the independent Linux/Rust architecture and extend the consumer mesh experience without replacing the existing foundation.

| Reference | Target |
|---|---|
| [Firewalla](https://help.firewalla.com/hc/en-us/sections/115000949433-Features) | Device-centric protection, traffic priorities, easy segmentation and multi-WAN controls |
| [Orbi](https://www.netgear.com/home/wifi/mesh/orbi/) | Guided mesh placement, backhaul health and roaming on qualified hardware; no security feature paywall |
| [UniFi](https://help.ui.com/hc/en-us/articles/5546542486551-Traffic-Policy-Management-in-UniFi) | Unified policy editor, topology and auditable device adoption |
| [Omada](https://www.tp-link.com/us/solution/omada-sdn/) | Multi-site gateway, switch and AP orchestration, independent local operation |
| [eero](https://www.eero.com/support/articles/what-advanced-features-does-eero-support) | Simple setup and family controls without subscription gates |
| [OPNsense](https://docs.opnsense.org/intro.html) | Advanced policy, IDS/IPS, routing and HA |
| [pfSense](https://docs.netgate.com/pfsense/en/latest/backup/index.html) | Configuration history, export and recoverability |
| [OpenWrt](https://github.com/openwrt/openwrt/releases) | Qualified embedded hardware, extensible services and upgrade portability |

Acceptance hypotheses from specific upstream reports: [OpenWrt #21655](https://github.com/openwrt/openwrt/issues/21655) and [#26370](https://github.com/openwrt/openwrt/issues/26370) motivate upgrade/configuration retention and backup-capacity tests; [UniFi adoption report](https://www.reddit.com/r/Ubiquiti/comments/1w71dxm/aps_u6_stuck_in_pending_adoption/) motivates bounded enrollment retries and actual-device/controller-state reconciliation. These reports are not claims about all models or releases. Reproduction and measured comparisons remain outstanding.

I prioritize Policy Studio's offline before/after flow impact as the first incremental change: compare both decisions and reasons, identify newly allowed/denied flows or changed reasons, never imply full network reachability. Next qualify stateful revocation, IPv6 control traffic, durable rollback, management reachability, then the bootable lab appliance. Keep AI optional, local-first and advisory; no automated privileged writes or external data transfer without consent. No controller or cloud dependency for forwarding.
