# Oreboot native service architecture

## Goal

Provide a small, predictable service lifecycle model inspired by the role of the
Windows Service Control Manager (SCM), using an original Oreboot API and
implementation. This is not copied Windows code and does not depend on Windows
internals.

## Current foundation

`kernel/src/service.rs` implements a fixed-capacity, allocation-free registry
and lifecycle state machine:

- Stable numeric service identifiers and static names.
- Boot, on-demand and manual startup metadata.
- Explicit capability bitmasks for future access-control integration.
- One declared dependency per service, checked before startup.
- Stopped, starting, running and failed states.
- Active dependents prevent a dependency from being stopped.
- Duplicate identifiers/names, invalid transitions and registry exhaustion
  return explicit errors.

The implementation is metadata and state management only. It does not launch
code, create processes, schedule threads, restart crashed services, expose IPC,
or grant capabilities. Those actions must not be simulated by marking a
service as running: a future process manager and syscall/IPC layer must provide
the execution boundary first.

## Planned architecture

1. **Kernel mechanisms:** process creation, scheduler, handles, memory isolation,
   IPC and a stable syscall ABI.
2. **Service manager:** service registration, dependency graph, lifecycle
   requests, health reporting and policy.
3. **Service host:** isolated userspace service processes with least-privilege
   capability sets.
4. **Boot policy:** start only essential services at boot; lazy-start optional
   services when requested.
5. **Recovery and observability:** bounded restart policy, crash reporting,
   resource accounting and structured event records.

## Security requirements

- A service's requested capabilities are declarations, not grants.
- The service manager must validate requests against a trusted policy.
- Service code must run outside the kernel once process isolation exists.
- IPC endpoints and handles must be permission checked.
- Dependency failures must be reported; do not silently start dependents.
- Critical services need explicit protected-stop policy.
- Restart loops must be rate-limited and observable.

## Validation

Run:

```sh
cargo test -p oreboot-kernel --target x86_64-unknown-linux-gnu
cargo check --workspace
```

The unit tests cover dependency ordering, dependent-stop protection, duplicate
registration, capacity limits and invalid lifecycle transitions.
