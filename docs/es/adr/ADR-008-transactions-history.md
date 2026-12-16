# ADR-008 — Transacciones e historial

Estado: Propuesto | Fecha de registro: 2026-12-16 | Aprobación específica: pendiente

## Contexto y problema
Cambios relevantes e historial CV enviado deben permanecer coherentes.

## Factores de decisión
Requisitos aprobados, límites arquitectónicos, verificabilidad y riesgo técnico.

## Opciones consideradas
- Cambios estado/auditoría atómicos e instantáneas enviadas inmutables.
- Sobrescrituras sin rastreo.

## Resultado propuesto
Cambios estado/auditoría atómicos e instantáneas enviadas inmutables.

## Consecuencias
Integridad histórica; política eliminación y retención abierta.

## Confirmación
Inyectar fallos de rollback y verificar historial y referencias.

## Referencias
SAD-003; [registro SAD](../02-sad/SAD-007-decisions-and-traceability.md). Responsable de decisión: propietario; aprobación pendiente.

[English](../../adr/ADR-008-transactions-history.md)
