#!/usr/bin/env python3
"""Rootless lab only: create three fresh namespaces, no host interface changes."""
import os
import pathlib
import shutil
import subprocess
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]
BIN = ROOT / "target/debug/gc-router"
CONF = ROOT / "examples/parity.conf"
NFT = shutil.which("nft") or "/usr/sbin/nft"

def ns(kind, pid="self"):
    return os.readlink(f"/proc/{pid}/ns/{kind}")

def run(*args, **kwargs):
    return subprocess.run(args, check=True, text=True, **kwargs)

SERVER = """import socket,sys
family=socket.AF_INET6 if ':' in sys.argv[1] else socket.AF_INET
tcp=sys.argv[3]=='tcp'
s=socket.socket(family,socket.SOCK_STREAM if tcp else socket.SOCK_DGRAM)
s.settimeout(1.5)
s.bind((sys.argv[1],int(sys.argv[2])))
if tcp:s.listen(1)
print('ready',flush=True)
try:
 if tcp:
  c,_=s.accept()
  with c:
   c.settimeout(1.5)
   payload=c.recv(32)
 else:payload,_=s.recvfrom(32)
 print('received' if payload==b'router-lab' else 'unexpected',flush=True)
except TimeoutError:print('timeout',flush=True)
"""
CLIENT = """import socket,sys
family=socket.AF_INET6 if ':' in sys.argv[1] else socket.AF_INET
tcp=sys.argv[3]=='tcp'
s=socket.socket(family,socket.SOCK_STREAM if tcp else socket.SOCK_DGRAM)
s.settimeout(0.7)
s.bind((sys.argv[1],0))
try:
 if tcp:s.connect((sys.argv[2],int(sys.argv[4])));s.sendall(b'router-lab')
 else:s.sendto(b'router-lab',(sys.argv[2],int(sys.argv[4])))
except TimeoutError:
 if not tcp:raise
"""

def endpoint():
    p = subprocess.Popen(["unshare", "-n", "--", "sleep", "90"])
    for _ in range(100):
        if p.poll() is not None:
            raise RuntimeError("endpoint namespace creation failed")
        if ns("net", p.pid) != ns("net"):
            return p
        time.sleep(.02)
    p.terminate()
    p.wait()
    raise RuntimeError("endpoint namespace readiness timeout")

def enter(p, *args, **kw):
    return run("nsenter", "-t", str(p.pid), "-n", "--", *args, **kw)

def connect(p, router_if, client_if, router4, client4, router6, client6):
    run("ip", "link", "add", router_if, "type", "veth", "peer", "name", client_if)
    run("ip", "link", "set", client_if, "netns", str(p.pid))
    run("ip", "addr", "add", router4+"/24", "dev", router_if)
    run("ip", "-6", "addr", "add", router6+"/64", "dev", router_if, "nodad")
    run("ip", "link", "set", router_if, "up")
    enter(p, "ip", "link", "set", "lo", "up")
    enter(p, "ip", "addr", "add", client4+"/24", "dev", client_if)
    enter(p, "ip", "-6", "addr", "add", client6+"/64", "dev", client_if, "nodad")
    enter(p, "ip", "link", "set", client_if, "up")
    enter(p, "ip", "route", "add", "default", "via", router4)
    enter(p, "ip", "-6", "route", "add", "default", "via", router6)

def trial(a,b,src,dst,proto,port,allowed):
    model = subprocess.check_output([BIN,"firewall","simulate",CONF,src,dst,proto,str(port)],text=True)
    assert model.startswith(("allow" if allowed else "deny")+":"),model
    server = subprocess.Popen(["nsenter","-t",str(b.pid),"-n","--",sys.executable,"-c",SERVER,dst,str(port),proto],stdout=subprocess.PIPE,text=True)
    try:
        import select
        if not select.select([server.stdout],[],[],3)[0] or server.stdout.readline().strip()!="ready":
            raise RuntimeError("receiver not ready")
        enter(a,sys.executable,"-c",CLIENT,src,dst,proto,str(port),timeout=3)
        output,_=server.communicate(timeout=4)
        assert server.returncode==0
        expected="received" if allowed else "timeout"
        assert output.strip()==expected,(src,dst,proto,port,output,model)
        print(f"PASS IPv{6 if ':' in src else 4} {proto} {port}: {expected}; {model.strip()}",flush=True)
    finally:
        if server.poll() is None:
            server.terminate()
            server.wait(timeout=3)

def lab():
    assert ns("net") != os.environ["ROUTER_PARENT_NET"]
    assert ns("user") != os.environ["ROUTER_PARENT_USER"]
    assert subprocess.check_output([NFT,"list","tables"],text=True).strip()==""
    children=[]
    try:
        for _ in range(2):
            children.append(endpoint())
        a,b=children
        assert len({ns("net"),ns("net",a.pid),ns("net",b.pid)})==3
        run("ip","link","set","lo","up")
        connect(a,"ra","ca","192.0.2.1","192.0.2.2","2001:db8:1::1","2001:db8:1::2")
        connect(b,"rb","cb","198.51.100.1","198.51.100.2","2001:db8:2::1","2001:db8:2::2")
        pathlib.Path("/proc/sys/net/ipv4/ip_forward").write_text("1")
        pathlib.Path("/proc/sys/net/ipv6/conf/all/forwarding").write_text("1")
        rules=subprocess.check_output([BIN,"firewall","preview",CONF],text=True)
        run(NFT,"-c","-f","-",input=rules)
        run(NFT,"-f","-",input=rules)
        for src,dst in [("192.0.2.2","198.51.100.2"),("2001:db8:1::2","2001:db8:2::2")]:
            for proto,port,allowed in [("udp",5300,True),("udp",5301,False),("tcp",4430,True),("tcp",4431,False)]:
                trial(a,b,src,dst,proto,port,allowed)
        run(NFT,"delete","table","inet","gc_router_lab")
        assert not subprocess.check_output([NFT,"list","tables"],text=True).strip()
        print("PASS 8 packet parity trials; lab table removed",flush=True)
    finally:
        for p in children:
            if p.poll() is None:p.terminate()
            p.wait(timeout=3)

if __name__=="__main__":
    if sys.argv[1:]==["--inside"]:
        lab()
    elif not sys.argv[1:]:
        env=dict(os.environ,ROUTER_PARENT_NET=ns("net"),ROUTER_PARENT_USER=ns("user"))
        run("unshare","-Urn","--",sys.executable,__file__,"--inside",env=env,timeout=60)
    else:
        raise SystemExit("usage: packet_parity.py")
