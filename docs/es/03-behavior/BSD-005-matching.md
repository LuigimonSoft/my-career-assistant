# BSD-005 — Compatibilidad laboral

Versión: 0.2.0 | Estado: revisión de línea base integrada — aprobación pendiente

Actor principal: candidato; los servicios externos actúan mediante adaptadores autorizados cuando corresponda. Escenarios especificados, no ejecutados.

## BEH-05-001 — Explicar compatibilidad

- Requisito: RF-05-001
- Reglas: —
- Aceptación: AC-04
- Precondición: existen perfil y vacante canónica.
- Entrada y acción: candidato solicita evaluación de ajuste.
- Resultado: evaluación identifica hechos de respaldo, carencias obligatorias y desconocidos para revisión.
- Alternativa/error: evidencia ausente es desconocida, no prueba de incompatibilidad; sin rechazo automático.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Explicar compatibilidad
  @BDD-05-001-01
  Escenario: Resultado principal
    Dado existen perfil y vacante canónica
    Cuando candidato solicita evaluación de ajuste
    Entonces evaluación identifica hechos de respaldo, carencias obligatorias y desconocidos para revisión
  @BDD-05-001-02
  Escenario: Mantener certificación no documentada como desconocida
    Dado existe perfil sin evidencia de certificación requerida
    Cuando la vacante exige certificación no documentada en perfil
    Entonces la evaluación marca evidencia de certificación desconocida y no rechaza automáticamente
```

[English](../../03-behavior/BSD-005-matching.md)

Historial: 0.1.0 — 2026-12-16, PR #4 integrado; 0.2.0 — escenarios concretos, revisión pendiente.
