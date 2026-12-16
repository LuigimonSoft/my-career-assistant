# ADR-002 — Tauri, Leptos and Tokio

Status: Proposed | Recorded: 2026-12-16 | Specific approval: pending

## Context and problem statement
Cross-platform desktop UI and native asynchronous operations.

## Decision drivers
Approved requirements, architecture boundaries, verifiability and technical risk.

## Considered options
- Tauri IPC, Leptos WASM, native Tokio; browser-compatible async in WASM.
- Native platform-specific UI; native Tokio I/O in browser WASM is not viable.

## Proposed decision outcome
Tauri IPC, Leptos WASM, native Tokio; browser-compatible async in WASM.

## Consequences
Shared Rust stack; bridge and platform compatibility need validation.

## Confirmation
Prototype typed IPC, cancellation and platform builds.

## References
SAD-001; [SAD register](../02-sad/SAD-007-decisions-and-traceability.md). Decision maker: owner; approval pending.

[Español](../es/adr/ADR-002-tauri-leptos-tokio.md)
