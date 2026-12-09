#![forbid(unsafe_code)]
pub mod journal;
pub mod stateful;
use std::{
    collections::{BTreeMap, BTreeSet},
    net::IpAddr,
    str::FromStr,
    sync::Arc,
    time::{Duration, Instant},
};

pub const MAX_INPUT: usize = 65_536;
const MAX_ZONES: usize = 32;
const MAX_SUBNETS: usize = 128;
const MAX_RULES: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for Error {}
type Result<T> = std::result::Result<T, Error>;
fn err(s: impl Into<String>) -> Error {
    Error(s.into())
}
fn name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 32
        && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Cidr {
    addr: IpAddr,
    prefix: u8,
}
fn bits(a: IpAddr) -> (u128, u8) {
    match a {
        IpAddr::V4(v) => (u32::from(v) as u128, 32),
        IpAddr::V6(v) => (u128::from(v), 128),
    }
}
fn mask(n: u128, p: u8, width: u8) -> u128 {
    if p == 0 {
        0
    } else {
        (n >> (width - p)) << (width - p)
    }
}
impl FromStr for Cidr {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        let (a, p) = s.split_once('/').ok_or_else(|| err("CIDR needs prefix"))?;
        let addr: IpAddr = a.parse().map_err(|_| err("invalid IP address"))?;
        let prefix: u8 = p.parse().map_err(|_| err("invalid prefix"))?;
        let (n, w) = bits(addr);
        if prefix > w || mask(n, prefix, w) != n {
            return Err(err("noncanonical CIDR"));
        }
        if matches!(addr,IpAddr::V6(a) if a.to_ipv4_mapped().is_some()) {
            return Err(err("IPv4-mapped IPv6 CIDR unsupported"));
        }
        Ok(Self { addr, prefix })
    }
}
impl Cidr {
    fn contains(self, a: IpAddr) -> bool {
        let (n, w) = bits(a);
        let (b, bw) = bits(self.addr);
        w == bw && mask(n, self.prefix, w) == b
    }
    fn overlaps(self, other: Self) -> bool {
        self.contains(other.addr) || other.contains(self.addr)
    }
}
impl std::fmt::Display for Cidr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.addr, self.prefix)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Trusted,
    Guest,
    Iot,
    External,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    Tcp,
    Udp,
}
impl FromStr for Protocol {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        match s {
            "tcp" => Ok(Self::Tcp),
            "udp" => Ok(Self::Udp),
            _ => Err(err("protocol must be tcp or udp")),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Allow,
    Deny,
}
impl std::fmt::Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct Zone {
    role: Role,
    subnets: BTreeSet<Cidr>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct Rule {
    id: String,
    src: String,
    dst: String,
    protocol: Option<Protocol>,
    port: Option<u16>,
    action: Action,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    zones: BTreeMap<String, Zone>,
    rules: Vec<Rule>,
}

impl Config {
    /// Strict, bounded, versioned lab configuration. No kernel state is read or changed.
    pub fn parse(text: &str) -> Result<Self> {
        if text.len() > MAX_INPUT {
            return Err(err("configuration exceeds 65536 bytes"));
        }
        let mut zones = BTreeMap::<String, Zone>::new();
        let mut rules = Vec::<Rule>::new();
        let mut ids = BTreeSet::new();
        let mut version = false;
        let mut count = 0;
        for (i, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let t: Vec<_> = line.split_ascii_whitespace().collect();
            let bad = |s: &str| err(format!("line {}: {}", i + 1, s));
            if !version {
                if t != ["version", "1"] {
                    return Err(bad("first directive must be version 1"));
                }
                version = true;
                continue;
            }
            match t.as_slice() {
                ["zone", n, role] => {
                    if !name(n) || zones.contains_key(*n) || zones.len() >= MAX_ZONES {
                        return Err(bad("invalid, duplicate or excessive zone"));
                    }
                    let role = match *role {
                        "trusted" => Role::Trusted,
                        "guest" => Role::Guest,
                        "iot" => Role::Iot,
                        "external" => Role::External,
                        _ => return Err(bad("unknown role")),
                    };
                    zones.insert(
                        n.to_string(),
                        Zone {
                            role,
                            subnets: BTreeSet::new(),
                        },
                    );
                }
                ["subnet", z, c] => {
                    if count >= MAX_SUBNETS {
                        return Err(bad("too many subnets"));
                    }
                    let cidr: Cidr = c.parse().map_err(|e: Error| bad(&e.0))?;
                    if zones
                        .values()
                        .flat_map(|x| x.subnets.iter())
                        .any(|x| x.overlaps(cidr))
                    {
                        return Err(bad("overlapping subnet"));
                    }
                    zones
                        .get_mut(*z)
                        .ok_or_else(|| bad("unknown zone"))?
                        .subnets
                        .insert(cidr);
                    count += 1;
                }
                ["rule", id, src, dst, proto, port, action] => {
                    if rules.len() >= MAX_RULES || !name(id) || !ids.insert(*id) {
                        return Err(bad("invalid, duplicate or excessive rule"));
                    }
                    if !zones.contains_key(*src) || !zones.contains_key(*dst) {
                        return Err(bad("unknown rule zone"));
                    }
                    let protocol = if *proto == "any" {
                        None
                    } else {
                        Some(proto.parse().map_err(|e: Error| bad(&e.0))?)
                    };
                    let port = if *port == "*" {
                        None
                    } else {
                        let p = port.parse::<u16>().map_err(|_| bad("invalid port"))?;
                        if p == 0 || protocol.is_none() {
                            return Err(bad("specific port needs tcp/udp and nonzero port"));
                        }
                        Some(p)
                    };
                    let action = match *action {
                        "allow" => Action::Allow,
                        "deny" => Action::Deny,
                        _ => return Err(bad("unknown action")),
                    };
                    let r = Rule {
                        id: id.to_string(),
                        src: src.to_string(),
                        dst: dst.to_string(),
                        protocol,
                        port,
                        action,
                    };
                    if rules.iter().any(|q| {
                        q.src == r.src
                            && q.dst == r.dst
                            && (q.protocol.is_none() || q.protocol == r.protocol)
                            && (q.port.is_none() || q.port == r.port)
                    }) {
                        return Err(bad("rule fully shadowed by an earlier rule"));
                    }
                    rules.push(r);
                }
                _ => return Err(bad("unknown directive or incorrect field count")),
            }
        }
        if !version || zones.is_empty() || zones.values().any(|z| z.subnets.is_empty()) {
            return Err(err("need version 1 and at least one subnet per zone"));
        }
        for r in &rules {
            if !zones[&r.src].subnets.iter().any(|a| {
                zones[&r.dst]
                    .subnets
                    .iter()
                    .any(|b| a.addr.is_ipv4() == b.addr.is_ipv4())
            }) {
                return Err(err(format!("rule {} has no common address family", r.id)));
            }
        }
        Ok(Self { zones, rules })
    }
    fn zone_for(&self, a: IpAddr) -> Option<&str> {
        self.zones
            .iter()
            .find(|(_, z)| z.subnets.iter().any(|c| c.contains(a)))
            .map(|(n, _)| n.as_str())
    }
    pub fn counts(&self) -> (usize, usize, usize) {
        (
            self.zones.len(),
            self.zones.values().map(|z| z.subnets.len()).sum(),
            self.rules.len(),
        )
    }
    /// First-match, stateless forwarded TCP/UDP model, not a live packet trace.
    pub fn simulate(&self, src: IpAddr, dst: IpAddr, p: Protocol, port: u16) -> Decision {
        if port == 0
            || src.is_ipv4() != dst.is_ipv4()
            || matches!(src,IpAddr::V6(a) if a.to_ipv4_mapped().is_some())
            || matches!(dst,IpAddr::V6(a) if a.to_ipv4_mapped().is_some())
        {
            return Decision {
                action: Action::Deny,
                reason: "unsupported-flow".into(),
            };
        }
        let (Some(s), Some(d)) = (self.zone_for(src), self.zone_for(dst)) else {
            return Decision {
                action: Action::Deny,
                reason: "unclassified-address".into(),
            };
        };
        for r in &self.rules {
            if r.src == s
                && r.dst == d
                && r.protocol.is_none_or(|x| x == p)
                && r.port.is_none_or(|x| x == port)
            {
                return Decision {
                    action: r.action,
                    reason: format!("rule:{}", r.id),
                };
            }
        }
        Decision {
            action: Action::Deny,
            reason: "default-deny".into(),
        }
    }
    /// Standalone *lab-only* nftables forward-chain preview. No command execution.
    pub fn nft_preview(&self) -> Result<String> {
        let mut out=String::from("# LAB ONLY: stateless forwarded TCP/UDP model; never apply on a live router\ntable inet gc_router_lab {\n chain forward {\n  type filter hook forward priority 0; policy drop;\n  ip6 saddr ::ffff:0:0/96 drop\n  ip6 daddr ::ffff:0:0/96 drop\n  tcp dport 0 drop\n  udp dport 0 drop\n");
        let mut expanded = 0;
        for r in &self.rules {
            for a in &self.zones[&r.src].subnets {
                for b in &self.zones[&r.dst].subnets {
                    if a.addr.is_ipv4() != b.addr.is_ipv4() {
                        continue;
                    }
                    expanded += 1;
                    if expanded > 4096 {
                        return Err(err("nft preview exceeds 4096 expanded rules"));
                    }
                    let family = if a.addr.is_ipv4() { "ip" } else { "ip6" };
                    let proto = match (r.protocol, r.port) {
                        (Some(Protocol::Tcp), Some(p)) => format!("tcp dport {p}"),
                        (Some(Protocol::Udp), Some(p)) => format!("udp dport {p}"),
                        (Some(Protocol::Tcp), None) => "meta l4proto tcp".into(),
                        (Some(Protocol::Udp), None) => "meta l4proto udp".into(),
                        _ => "meta l4proto { tcp, udp }".into(),
                    };
                    let verdict = if r.action == Action::Allow {
                        "accept"
                    } else {
                        "drop"
                    };
                    out.push_str(&format!("  {family} saddr {a} {family} daddr {b} {proto} {verdict} comment \"{}\"\n",r.id));
                }
            }
        }
        out.push_str(" }\n}\n");
        Ok(out)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    pub action: Action,
    pub reason: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diff {
    pub added_zones: Vec<String>,
    pub removed_zones: Vec<String>,
    pub changed_zones: Vec<String>,
    pub rules_changed: bool,
}
pub fn diff(a: &Config, b: &Config) -> Diff {
    Diff {
        added_zones: b
            .zones
            .keys()
            .filter(|k| !a.zones.contains_key(*k))
            .cloned()
            .collect(),
        removed_zones: a
            .zones
            .keys()
            .filter(|k| !b.zones.contains_key(*k))
            .cloned()
            .collect(),
        changed_zones: a
            .zones
            .iter()
            .filter(|(k, v)| b.zones.get(*k).is_some_and(|w| w != *v))
            .map(|(k, _)| k.clone())
            .collect(),
        rules_changed: a.rules != b.rules,
    }
}

/// In-memory transaction model only. No persistence, privilege or network side effects.
#[derive(Debug)]
pub struct Engine {
    identity: Arc<()>,
    generation: u64,
    current: Config,
    pending: Option<Pending>,
}
#[derive(Debug)]
pub struct Plan {
    identity: Arc<()>,
    generation: u64,
    base: Config,
    candidate: Config,
}
#[derive(Debug)]
struct Pending {
    token: u64,
    previous: Config,
    last_observed: Instant,
    deadline: Instant,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Confirmed,
    RolledBack,
    Waiting,
    Idle,
}
impl Engine {
    pub fn new(config: Config) -> Self {
        Self {
            identity: Arc::new(()),
            generation: 0,
            current: config,
            pending: None,
        }
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn current(&self) -> &Config {
        &self.current
    }
    pub fn plan(&self, candidate: Config) -> Result<Plan> {
        if self.pending.is_some() {
            return Err(err("transaction pending"));
        }
        if candidate == self.current {
            return Err(err("no configuration change"));
        }
        Ok(Plan {
            identity: Arc::clone(&self.identity),
            generation: self.generation,
            base: self.current.clone(),
            candidate,
        })
    }
    pub fn stage(&mut self, plan: Plan, now: Instant, timeout: Duration) -> Result<u64> {
        if self.pending.is_some()
            || !Arc::ptr_eq(&self.identity, &plan.identity)
            || plan.generation != self.generation
            || plan.base != self.current
        {
            return Err(err("stale plan or pending transaction"));
        }
        if timeout.is_zero() || timeout > Duration::from_secs(300) {
            return Err(err("timeout must be >0 and <=300 seconds"));
        }
        let deadline = now
            .checked_add(timeout)
            .ok_or_else(|| err("deadline overflow"))?;
        if self.generation > u64::MAX - 2 {
            return Err(err("generation exhausted"));
        }
        self.generation += 1;
        let previous = std::mem::replace(&mut self.current, plan.candidate);
        self.pending = Some(Pending {
            token: self.generation,
            previous,
            last_observed: now,
            deadline,
        });
        Ok(self.generation)
    }
    fn rollback(&mut self) -> Outcome {
        let p = self.pending.take().expect("pending invariant");
        self.current = p.previous;
        self.generation += 1;
        Outcome::RolledBack
    }
    pub fn tick(&mut self, now: Instant) -> Result<Outcome> {
        match self.pending.as_mut() {
            None => Ok(Outcome::Idle),
            Some(p) if now < p.last_observed => Err(err("clock moved backwards")),
            Some(p) if now >= p.deadline => Ok(self.rollback()),
            Some(p) => {
                p.last_observed = now;
                Ok(Outcome::Waiting)
            }
        }
    }
    pub fn confirm(&mut self, token: u64, now: Instant, health_passed: bool) -> Result<Outcome> {
        let p = self
            .pending
            .as_mut()
            .ok_or_else(|| err("no pending transaction"))?;
        if now < p.last_observed {
            return Err(err("clock moved backwards"));
        }
        if now >= p.deadline {
            return Ok(self.rollback());
        }
        p.last_observed = now;
        if p.token != token {
            return Err(err("invalid transaction token"));
        }
        if !health_passed {
            return Ok(self.rollback());
        }
        self.pending = None;
        Ok(Outcome::Confirmed)
    }
}
