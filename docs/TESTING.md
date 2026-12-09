# Testing and release


I qualify with unit/property/fuzz/schema tests, isolated namespaces/VM, signed reproducible image and A/B recovery, real hardware, accessible browser E2E, negative auth, privilege and privacy tests. Test stale plans, lockout, power loss, interrupted writes, controller outage, DNS/WAN failures, IPv6, loss/load, storage issues and migration round trips. Compare desired/applied state; simulation does not prove physical results.
Targets: near line-rate basic routing on qualified hardware; benchmark 1/2.5/10/25 GbE with packet sizes, IMIX, CPU, NIC, versions and feature settings; report IDS/IPS independently; measure latency/jitter, queues, failover and recovery. 99.99% HA objective, not SLA. Separate embedded/appliance resource budgets. WCAG 2.2 AA target. No baseline measurements.
Release gates: exact source/tree, protected PR checks, component/distribution license and SBOM, security review, signed artifacts, hardware matrix, recovery, accessibility, benchmarks, all applicable MIPS and evidence-backed lifecycle. No Anchor before verified acceptance.
