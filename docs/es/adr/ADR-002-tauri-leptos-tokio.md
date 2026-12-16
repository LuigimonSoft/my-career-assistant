# ADR-002 — Tauri, Leptos y Tokio

Estado: Propuesto | Fecha de registro: 2026-12-16 | Aprobación específica: pendiente

## Contexto y problema
UI de escritorio multiplataforma y operaciones asíncronas nativas.

## Factores de decisión
Requisitos aprobados, límites arquitectónicos, verificabilidad y riesgo técnico.

## Opciones consideradas
- IPC Tauri, Leptos WASM, Tokio nativo; async compatible navegador en WASM.
- UI nativa específica de plataforma; E/S Tokio nativa en WASM navegador no viable.

## Resultado propuesto
IPC Tauri, Leptos WASM, Tokio nativo; async compatible navegador en WASM.

## Consecuencias
Stack Rust compartido; validar puente y compatibilidad.

## Confirmación
Probar IPC tipado, cancelación y builds por plataforma.

## Referencias
SAD-001; [registro SAD](../02-sad/SAD-007-decisions-and-traceability.md). Responsable de decisión: propietario; aprobación pendiente.

[English](../../adr/ADR-002-tauri-leptos-tokio.md)
