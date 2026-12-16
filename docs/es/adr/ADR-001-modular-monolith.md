# ADR-001 — Monolito modular

Estado: Propuesto | Fecha de registro: 2026-12-16 | Aprobación específica: pendiente

## Contexto y problema
El MVP debe funcionar localmente y mantener límites de dominio.

## Factores de decisión
Requisitos aprobados, límites arquitectónicos, verificabilidad y riesgo técnico.

## Opciones consideradas
- Monolito modular con puertos hexagonales.
- Microservicios o monolito acoplado.

## Resultado propuesto
Monolito modular con puertos hexagonales.

## Consecuencias
Despliegue local simple; requiere exigir límites de dependencias.

## Confirmación
Comprobar grafo de dependencias y propiedad de contextos.

## Referencias
SAD-002; [registro SAD](../02-sad/SAD-007-decisions-and-traceability.md). Responsable de decisión: propietario; aprobación pendiente.

[English](../../adr/ADR-001-modular-monolith.md)
