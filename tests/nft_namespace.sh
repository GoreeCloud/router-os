#!/bin/sh
# Run exclusively in a new rootless user + network namespace.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
hostns=$(readlink /proc/self/ns/net)
export HOST_NETNS="$hostns"
export ROUTER_LAB_ROOT="$root"
unshare -Urn sh -eu <<'LAB'
test "$(readlink /proc/self/ns/net)" != "$HOST_NETNS"
nft=$(command -v nft || true)
test -n "$nft" || nft=/usr/sbin/nft
test -x "$nft"
test -z "$("$nft" list tables)"
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
"$ROUTER_LAB_ROOT/target/debug/gc-router" firewall preview "$ROUTER_LAB_ROOT/examples/lab.conf" > "$tmp"
"$nft" -c -f "$tmp"
test -z "$("$nft" list tables)"
"$nft" -f "$tmp"
"$nft" list table inet gc_router_lab
"$nft" delete table inet gc_router_lab
test -z "$("$nft" list tables)"
printf '%s\n' 'PASS: fresh isolated namespace check, load, readback and cleanup'
LAB
test "$(readlink /proc/self/ns/net)" = "$hostns"
