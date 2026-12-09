# Open-source audit


I record candidate inventory and review gates, not a completed source/license/security audit. Prior preliminary review lacks exact pinned evidence in this documentation turn. No upstream code imported or executed.
| Repository | Inspection scope |
|---|---|
| https://github.com/torvalds/linux | Kernel, drivers, nftables/netlink, licensing and firmware |
| https://github.com/buildroot/buildroot | Reproducible image, legal-info and supported targets |
| https://github.com/openwrt/openwrt | Device targets, upgrades, wireless |
| https://git.openwrt.org/project/firewall4/ | nftables generation and ordering |
| https://github.com/opnsense/core | Workflow, export and recovery |
| https://github.com/pfsense/pfsense | Configuration, recovery, precise terms |
| https://github.com/vyos/vyos-1x | Configuration/commit patterns |
| https://github.com/FRRouting/frr | Zebra and routing protocols |
| https://git.zx2c4.com/wireguard-tools/ | VPN tooling |
| https://github.com/strongswan/strongswan | IKE/IPsec |
| https://github.com/OpenVPN/openvpn | OpenVPN |
| https://github.com/OISF/suricata | IDS/IPS |
| https://gitlab.isc.org/isc-projects/kea | DHCP |
| https://github.com/NLnetLabs/unbound | DNS validation |
| https://github.com/rauc/rauc | Signed A/B and bootloader |
| https://github.com/acassen/keepalived | VRRP |
| https://github.com/xdp-project/xdp-tools | XDP |
| https://github.com/openvswitch/ovs | Optional virtual switching |
| https://github.com/openconfig | Telemetry/data models |
Also review nftables, iproute2/TC, hostapd, conntrack-tools and firmware. UniFi/Omada proprietary product references only. Pin commits, inspect source/license/notices/maintenance/advisories/dependencies/security/compatibility, test and record accepted/rejected alternatives. GPLv2-only/AGPL linking incompatibility must be resolved by lawful component separation or alternative selection. No admission until qualification.
