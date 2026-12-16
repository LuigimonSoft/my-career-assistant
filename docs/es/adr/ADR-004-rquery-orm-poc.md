# ADR-004 — Prueba de concepto rquery-orm

Estado: Propuesto | Fecha de registro: 2026-12-16 | Aprobación específica: pendiente

## Contexto y problema
Soporte SQLite no demostrado.

## Factores de decisión
Requisitos aprobados, límites arquitectónicos, verificabilidad y riesgo técnico.

## Opciones consideradas
- Validar rquery-orm antes de adopción en producción.
- Extender ORM o adaptador temporal si faltan capacidades, sujeto a aprobación.

## Resultado propuesto
Validar rquery-orm antes de adopción en producción.

## Consecuencias
Evitar compromiso prematuro; esfuerzo de prototipo.

## Confirmación
Verificar migraciones, transacciones, FK, parámetros, tipos, concurrencia, rollback e integración Tokio.

## Referencias
SAD-003; [registro SAD](../02-sad/SAD-007-decisions-and-traceability.md). Responsable de decisión: propietario; aprobación pendiente.

[English](../../adr/ADR-004-rquery-orm-poc.md)
