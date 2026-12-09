//! Explicitly bound, stateful TCP/UDP lab preview. No kernel writes.
use super::{err, Action, Config, Protocol, Result, MAX_INPUT};
use std::collections::{BTreeMap, BTreeSet};
use std::net::IpAddr;
#[derive(Debug)]
pub struct BoundPolicy<'a> {
    config: &'a Config,
    bindings: BTreeMap<String, String>,
}
impl<'a> BoundPolicy<'a> {
    pub fn parse(config: &'a Config, text: &str) -> Result<Self> {
        if text.len() > MAX_INPUT {
            return Err(err("binding input too large"));
        }
        let mut bindings = BTreeMap::new();
        let mut interfaces = BTreeSet::new();
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let parts: Vec<_> = line.split_ascii_whitespace().collect();
            let ["bind", zone, iface] = parts.as_slice() else {
                return Err(err("expected bind ZONE IFACE"));
            };
            if !config.zones.contains_key(*zone)
                || bindings.contains_key(*zone)
                || !interfaces.insert(*iface)
                || iface.is_empty()
                || iface.len() > 15
                || *iface == "lo"
                || !iface
                    .bytes()
                    .all(|x| x.is_ascii_alphanumeric() || x == b'-' || x == b'_')
            {
                return Err(err("unknown/duplicate zone or invalid/duplicate interface"));
            }
            bindings.insert(zone.to_string(), iface.to_string());
        }
        if bindings.len() != config.zones.len() {
            return Err(err("every zone needs exactly one interface"));
        }
        Ok(Self { config, bindings })
    }
    /// Only evaluates new-flow policy; TCP handshake and kernel conntrack are not simulated.
    pub fn simulate_new(
        &self,
        ingress: &str,
        egress: &str,
        src: IpAddr,
        dst: IpAddr,
        proto: Protocol,
        port: u16,
    ) -> super::Decision {
        let correct = |addr, iface| {
            self.config
                .zone_for(addr)
                .and_then(|z| self.bindings.get(z))
                .is_some_and(|n| n == iface)
        };
        if !correct(src, ingress) || !correct(dst, egress) {
            return super::Decision {
                action: Action::Deny,
                reason: "interface-address-mismatch".into(),
            };
        }
        self.config.simulate(src, dst, proto, port)
    }
    pub fn preview(&self) -> Result<String> {
        use std::fmt::Write;
        let mut out=String::from("# LAB ONLY: fresh isolated namespace, stateful forwarded TCP/UDP; no live use\ntable inet gc_router_state_lab {\n");
        for (chain, key, field) in [
            ("ingress", "iifname", "saddr"),
            ("egress", "oifname", "daddr"),
        ] {
            writeln!(out, " chain {chain} {{").unwrap();
            for (zone, iface) in &self.bindings {
                for family in ["ip", "ip6"] {
                    let subnets = self.config.zones[zone]
                        .subnets
                        .iter()
                        .filter(|c| c.addr.is_ipv4() == (family == "ip"))
                        .map(ToString::to_string)
                        .collect::<Vec<_>>();
                    if !subnets.is_empty() {
                        writeln!(
                            out,
                            "  {key} \"{iface}\" {family} {field} {{ {} }} return",
                            subnets.join(", ")
                        )
                        .unwrap();
                    }
                }
            }
            writeln!(out, "  counter drop comment \"{chain}-mismatch\"\n }}").unwrap();
        }
        out.push_str(" chain forward {\n  type filter hook forward priority 0; policy drop;\n  ip6 saddr ::ffff:0:0/96 counter drop\n  ip6 daddr ::ffff:0:0/96 counter drop\n  jump ingress\n  jump egress\n  ct state invalid counter drop comment \"invalid-state\"\n  tcp dport 0 counter drop\n  udp dport 0 counter drop\n  ct state established ct mark 0x47524301 meta l4proto { tcp, udp } counter accept comment \"admitted-established\"\n");
        let mut count = 0;
        for rule in &self.config.rules {
            for a in &self.config.zones[&rule.src].subnets {
                for b in &self.config.zones[&rule.dst].subnets {
                    if a.addr.is_ipv4() != b.addr.is_ipv4() {
                        continue;
                    }
                    let family = if a.addr.is_ipv4() { "ip" } else { "ip6" };
                    for proto in [Protocol::Tcp, Protocol::Udp] {
                        if rule.protocol.is_some_and(|x| x != proto) {
                            continue;
                        }
                        count += 1;
                        if count > 4096 {
                            return Err(err("stateful preview expansion limit"));
                        }
                        let transport = if proto == Protocol::Tcp { "tcp" } else { "udp" };
                        let selector = match rule.port {
                            Some(p) => format!("{transport} dport {p}"),
                            None => format!("meta l4proto {transport}"),
                        };
                        let verdict = if rule.action == Action::Allow {
                            if proto == Protocol::Tcp {
                                "tcp flags & (fin | syn | rst | ack) == syn ct mark set 0x47524301 counter accept"
                            } else {
                                "ct mark set 0x47524301 counter accept"
                            }
                        } else {
                            "counter drop"
                        };
                        writeln!(out,"  ct state new iifname \"{}\" oifname \"{}\" {family} saddr {a} {family} daddr {b} {selector} {verdict} comment \"rule:{}\"",self.bindings[&rule.src],self.bindings[&rule.dst],rule.id).unwrap();
                    }
                }
            }
        }
        out.push_str("  counter drop comment \"default-deny\"\n }\n}\n");
        Ok(out)
    }
}
