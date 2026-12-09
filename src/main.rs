#![forbid(unsafe_code)]
use gc_router::{diff, Config, MAX_INPUT};
use std::{
    fs::File,
    io::{Read, Write},
    process::ExitCode,
};
fn read(path: &str) -> Result<Config, Box<dyn std::error::Error>> {
    if !std::fs::symlink_metadata(path)?.file_type().is_file() {
        return Err("configuration must be a regular file, not a symlink or special file".into());
    }
    let f = File::open(path)?;
    if !f.metadata()?.is_file() {
        return Err("configuration must be a regular file".into());
    }
    let mut b = Vec::new();
    f.take((MAX_INPUT + 1) as u64).read_to_end(&mut b)?;
    Ok(Config::parse(std::str::from_utf8(&b)?)?)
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
        ["firewall","simulate",file,src,dst,proto,port]=>{let d=read(file)?.simulate(src.parse()?,dst.parse()?,proto.parse()?,port.parse()?);println!("{}: {} (offline model)",d.action,d.reason)},
        ["firewall","preview",file]=>std::io::stdout().lock().write_all(read(file)?.nft_preview()?.as_bytes())?,
        _=>return Err("usage: gc-router version | config validate FILE | config plan BASE CANDIDATE | firewall simulate FILE SRC DST tcp|udp PORT | firewall preview FILE".into())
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
