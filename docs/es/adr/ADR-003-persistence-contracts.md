# ADR-003 — Contratos de persistencia

Estado: Propuesto | Fecha de registro: 2026-12-16 | Aprobación específica: pendiente

## Contexto y problema
SQLite offline y PostgreSQL futuro deben conservar semántica del dominio.

## Factores de decisión
Requisitos aprobados, límites arquitectónicos, verificabilidad y riesgo técnico.

## Opciones consideradas
- Puertos repositorio y unidad de trabajo; SQLite local y PostgreSQL futuro.
- SQL directo en casos de uso.

## Resultado propuesto
Puertos repositorio y unidad de trabajo; SQLite local y PostgreSQL futuro.

## Consecuencias
Adaptadores reemplazables; paridad requiere pruebas.

## Confirmación
Ejecutar contratos de repositorio en cada adaptador disponible.

## Referencias
SAD-003; [registro SAD](../02-sad/SAD-007-decisions-and-traceability.md). Responsable de decisión: propietario; aprobación pendiente.

[English](../../adr/ADR-003-persistence-contracts.md)
