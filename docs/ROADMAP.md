# LIQUID engineering roadmap

This roadmap separates the usable desktop foundation from network capabilities that require privileged Windows components and remote infrastructure.

## Phase 1 — Desktop foundation

- [x] Tauri 2 shell and Vite frontend
- [x] Dark glass UI and app selection
- [x] Native runtime health reporting
- [x] Local per-app DNS policy persistence
- [x] Explicit non-functional status for routing and FPS optimization
- [ ] Windows build and installer verification
- [ ] Bundle Peyda font files and final icon assets

## Phase 2 — Local diagnostics and DNS

- [ ] Shared asynchronous DoH client with bounded timeouts and connection pooling
- [ ] Resolver benchmark with repeated samples, median latency, success rate, and domain coverage
- [ ] DNS proxy bound to loopback only, with UDP/TCP handling and cache
- [ ] Process identity mapping for DNS requests
- [ ] Per-app policy enforcement, starting with Spotify
- [ ] IPv4/IPv6 behavior, fallback, loop prevention, and DNS leak tests
- [ ] Backup and rollback of Windows DNS settings changed by the service

DNS preferences in Phase 1 are configuration only. They do not change Windows DNS or application traffic.

## Phase 3 — Windows network service

- [ ] Dedicated Windows Service with least privilege
- [ ] Authenticated, access-controlled IPC between UI and service
- [ ] WFP-based process and flow classification
- [ ] Safe install, upgrade, recovery, and uninstall behavior
- [ ] Diagnostics and event logging without collecting unnecessary user data

## Phase 4 — Actual routing data plane

- [ ] Define authenticated tunnel protocol and threat model
- [ ] Edge server that forwards real user traffic (not just a probe endpoint)
- [ ] Route selection and health checks based on measured results
- [ ] Session lifecycle, reconnect, MTU, DNS handling, IPv4/IPv6, and failure recovery
- [ ] End-to-end tests with real traffic before exposing a Connect-success state

A VPS/domain and operational Edge infrastructure are required before production routing can be tested.

## Phase 5 — Accounts and product operations

- [ ] Central API for accounts, subscriptions, entitlements, Edge registry, and usage
- [ ] Secure device/session registration and revocation
- [ ] Subscription enforcement and billing integration
- [ ] Privacy, retention, abuse controls, and operational monitoring

## Phase 6 — Game and system integrations

- [ ] Process/game detection with executable path, PID, child processes, and lifecycle updates
- [ ] Game profiles backed by verified network behavior
- [ ] FPS optimization only after defining measurable, reversible actions
- [ ] Before/after testing and rollback for every system optimization
