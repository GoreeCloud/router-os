#![forbid(unsafe_code)]
use gc_router::{diff, Config, MAX_INPUT};
use std::{
    fs::File,
    io::{Read, Write},
    process::ExitCode,
};
fn read_text(path: &str) -> Result<String, Box<dyn std::error::Error>> {
    if !std::fs::symlink_metadata(path)?.file_type().is_file() {
        return Err("configuration must be a regular file, not a symlink or special file".into());
    }
    let f = File::open(path)?;
    if !f.metadata()?.is_file() {
        return Err("configuration must be a regular file".into());
    }
    let mut b = Vec::new();
    f.take((MAX_INPUT + 1) as u64).read_to_end(&mut b)?;
    if b.len() > MAX_INPUT {
        return Err("configuration too large".into());
    }
    Ok(String::from_utf8(b)?)
}
fn read(path: &str) -> Result<Config, Box<dyn std::error::Error>> {
    Ok(Config::parse(&read_text(path)?)?)
}
fn report(s: gc_router::journal::Snapshot) {
    println!(
        "revision={} pending={} (offline journal only)",
        s.revision,
        s.pending.is_some()
    );
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|s| s.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<_, _>>()?;
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice(){
        ["version"]|["--version"]=>println!("gc-router {} (offline development foundation)",env!("CARGO_PKG_VERSION")),
        ["config","validate",file]=>{let(z,s,r)=read(file)?.counts();println!("valid: {z} zones, {s} subnets, {r} rules; offline only")},
        ["config","plan",base,candidate]=>{let a=read(base)?;let b=read(candidate)?;println!("{:#?}",diff(&a,&b));println!("Offline diff only; no approval or live apply")},
        ["firewall","compare",base,candidate,src,dst,proto,port]=>{
            let src=src.parse()?;let dst=dst.parse()?;let proto=proto.parse()?;let port=port.parse()?;
            let before=read(base)?.simulate(src,dst,proto,port);
            let after=read(candidate)?.simulate(src,dst,proto,port);
            let change=match (before.action,after.action) {
                (gc_router::Action::Deny,gc_router::Action::Allow)=>"newly-allowed",
                (gc_router::Action::Allow,gc_router::Action::Deny)=>"newly-denied",
                _ if before.reason!=after.reason=>"reason-changed",
                _=>"unchanged",
            };
            println!("before: {}: {}",before.action,before.reason);
            println!("after: {}: {}",after.action,after.reason);
            println!("impact: {change} (single offline stateless flow; not an apply or full policy proof)");
        },
        ["firewall","simulate",file,src,dst,proto,port]=>{let d=read(file)?.simulate(src.parse()?,dst.parse()?,proto.parse()?,port.parse()?);println!("{}: {} (offline model)",d.action,d.reason)},
        ["firewall","stateful-preview",file,bindings]=>{let c=read(file)?;let b=gc_router::stateful::BoundPolicy::parse(&c,&read_text(bindings)?)?;std::io::stdout().lock().write_all(b.preview()?.as_bytes())?},
        ["firewall","simulate-new",file,bindings,ingress,egress,src,dst,proto,port]=>{let c=read(file)?;let b=gc_router::stateful::BoundPolicy::parse(&c,&read_text(bindings)?)?;let d=b.simulate_new(ingress,egress,src.parse()?,dst.parse()?,proto.parse()?,port.parse()?);println!("{}: {} (new-flow model only)",d.action,d.reason)},
        ["firewall","preview",file]=>std::io::stdout().lock().write_all(read(file)?.nft_preview()?.as_bytes())?,
        ["journal","init",dir,file]=>report(gc_router::journal::init(std::path::Path::new(dir),&read_text(file)?)?),
        ["journal","status",dir]=>report(gc_router::journal::load(std::path::Path::new(dir))?),
        ["journal","stage",dir,revision,file]=>report(gc_router::journal::stage(std::path::Path::new(dir),revision.parse()?,&read_text(file)?)?),
        ["journal","confirm",dir,revision,"--offline-confirm"]=>report(gc_router::journal::finish(std::path::Path::new(dir),revision.parse()?,true)?),
        ["journal","simulate",dir,src,dst,proto,port]=>{let s=gc_router::journal::load(std::path::Path::new(dir))?;let d=s.committed.simulate(src.parse()?,dst.parse()?,proto.parse()?,port.parse()?);println!("{}: {} (committed offline journal revision {})",d.action,d.reason,s.revision)},
        ["journal","recover",dir,revision]=>report(gc_router::journal::finish(std::path::Path::new(dir),revision.parse()?,false)?),
        _=>return Err("usage: gc-router version | config validate FILE | config plan BASE CANDIDATE | firewall simulate FILE SRC DST tcp|udp PORT | firewall compare BASE CANDIDATE SRC DST tcp|udp PORT | firewall preview FILE | firewall stateful-preview FILE BINDINGS | firewall simulate-new FILE BINDINGS IN OUT SRC DST tcp|udp PORT | journal init DIR FILE | journal status DIR | journal stage DIR REV FILE | journal confirm DIR REV --offline-confirm | journal recover DIR REV | journal simulate DIR SRC DST tcp|udp PORT".into())
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
