#!/usr/bin/env python3
"""Isolated, rootless stateful policy qualification; never use host network."""
import json
import os
import pathlib
import select
import subprocess
import sys
import packet_parity as lab

ROOT, BIN, NFT = lab.ROOT, lab.BIN, lab.NFT
CONF = ROOT / "examples/stateful.conf"
BIND = ROOT / "examples/stateful.bind"
TABLE = "gc_router_state_lab"
SERVER = """import socket,sys
family=socket.AF_INET6 if ':' in sys.argv[1] else socket.AF_INET
tcp=sys.argv[3]=='tcp'
s=socket.socket(family,socket.SOCK_STREAM if tcp else socket.SOCK_DGRAM)
s.settimeout(1.4)
s.bind((sys.argv[1],int(sys.argv[2])))
if tcp:s.listen(1)
print('ready',flush=True)
try:
 if tcp:
  c,_=s.accept()
  with c:
   c.settimeout(1.4)
   payload=c.recv(32)
   if payload==b'router-lab':c.sendall(b'reply')
 else:
  payload,peer=s.recvfrom(32)
  if payload==b'router-lab':s.sendto(b'reply',peer)
 print('received' if payload==b'router-lab' else 'unexpected',flush=True)
except TimeoutError:print('timeout',flush=True)
"""
CLIENT = """import socket,sys
family=socket.AF_INET6 if ':' in sys.argv[1] else socket.AF_INET
tcp=sys.argv[3]=='tcp'
s=socket.socket(family,socket.SOCK_STREAM if tcp else socket.SOCK_DGRAM)
s.settimeout(.8)
s.bind((sys.argv[1],0))
try:
 s.connect((sys.argv[2],int(sys.argv[4])))
 s.sendall(b'router-lab')
 print('reply' if s.recv(32)==b'reply' else 'unexpected')
except TimeoutError:print('timeout')
"""
def counters():
    result=json.loads(subprocess.check_output([NFT,"-j","list","table","inet",TABLE],text=True))
    out={}
    for entry in result["nftables"]:
        r=entry.get("rule",{})
        comment=r.get("comment")
        for e in r.get("expr",[]):
            if "counter" in e and comment:
                out[comment]=out.get(comment,0)+e["counter"]["packets"]
    return out

def trial(a,b,ingress,egress,src,dst,proto,port,allowed,reason):
    model=subprocess.check_output([BIN,"firewall","simulate-new",CONF,BIND,ingress,egress,src,dst,proto,str(port)],text=True)
    assert model.startswith(("allow" if allowed else "deny")+":"),model
    before=counters()
    server=subprocess.Popen(["nsenter","-t",str(b.pid),"-n","--",sys.executable,"-c",SERVER,dst,str(port),proto],stdout=subprocess.PIPE,text=True)
    try:
        if not select.select([server.stdout],[],[],3)[0] or server.stdout.readline().strip()!="ready":
            raise RuntimeError("receiver not ready")
        reply=lab.enter(a,sys.executable,"-c",CLIENT,src,dst,proto,str(port),timeout=3,capture_output=True).stdout.strip()
        output,_=server.communicate(timeout=4)
        assert server.returncode==0
        assert (reply,output.strip())==(("reply","received") if allowed else ("timeout","timeout")),(src,dst,proto,port,reply,output)
        after=counters()
        assert after.get(reason,0)>before.get(reason,0),(reason,before,after)
        if allowed:assert after.get("admitted-established",0)>before.get("admitted-established",0)
        print(f"PASS IPv{6 if ':' in src else 4} {proto} {port}: {reply}; counter {reason} increased",flush=True)
    finally:
        if server.poll() is None:
            server.terminate()
            server.wait(timeout=3)

def main():
    assert lab.ns("net")!=os.environ["ROUTER_PARENT_NET"]
    assert lab.ns("user")!=os.environ["ROUTER_PARENT_USER"]
    assert not subprocess.check_output([NFT,"list","tables"],text=True).strip()
    children=[]
    try:
        for _ in range(2):children.append(lab.endpoint())
        a,b=children
        assert len({lab.ns("net"),lab.ns("net",a.pid),lab.ns("net",b.pid)})==3
        lab.run("ip","link","set","lo","up")
        lab.connect(a,"ra","ca","192.0.2.1","192.0.2.2","2001:db8:1::1","2001:db8:1::2")
        lab.connect(b,"rb","cb","198.51.100.1","198.51.100.2","2001:db8:2::1","2001:db8:2::2")
        pathlib.Path("/proc/sys/net/ipv4/ip_forward").write_text("1")
        pathlib.Path("/proc/sys/net/ipv6/conf/all/forwarding").write_text("1")
        # Disable only the isolated router's reverse-path check to test our own ingress rule.
        for iface in ("all","ra","rb"):
            pathlib.Path(f"/proc/sys/net/ipv4/conf/{iface}/rp_filter").write_text("0")
        rules=subprocess.check_output([BIN,"firewall","stateful-preview",CONF,BIND],text=True)
        lab.run(NFT,"-c","-f","-",input=rules)
        lab.run(NFT,"-f","-",input=rules)
        for src,dst in [("192.0.2.2","198.51.100.2"),("2001:db8:1::2","2001:db8:2::2")]:
            for proto,port,allow,reason in [("tcp",4430,True,"rule:tcp-test"),("udp",5300,True,"rule:udp-test"),("udp",5301,False,"rule:blocked"),("tcp",4431,False,"default-deny")]:
                trial(a,b,"ra","rb",src,dst,proto,port,allow,reason)
            trial(b,a,"rb","ra",dst,src,"tcp",4430,False,"default-deny")
        lab.enter(a,"ip","addr","add","198.51.100.99/32","dev","ca")
        lab.enter(a,"ip","-6","addr","add","2001:db8:2::99/128","dev","ca","nodad")
        trial(a,b,"ra","rb","198.51.100.99","198.51.100.2","udp",5300,False,"ingress-mismatch")
        trial(a,b,"ra","rb","2001:db8:2::99","2001:db8:2::2","udp",5300,False,"ingress-mismatch")
        lab.run(NFT,"delete","table","inet",TABLE)
        assert not subprocess.check_output([NFT,"list","tables"],text=True).strip()
        print("PASS 12 stateful trials and rule attribution; lab table removed",flush=True)
    finally:
        for p in children:
            if p.poll() is None:p.terminate()
            p.wait(timeout=3)

if __name__=="__main__":
    if sys.argv[1:]==["--inside"]:main()
    elif not sys.argv[1:]:
        env=dict(os.environ,ROUTER_PARENT_NET=lab.ns("net"),ROUTER_PARENT_USER=lab.ns("user"))
        lab.run("unshare","-Urn","--",sys.executable,__file__,"--inside",env=env,timeout=60)
    else:raise SystemExit("usage: stateful_parity.py")
