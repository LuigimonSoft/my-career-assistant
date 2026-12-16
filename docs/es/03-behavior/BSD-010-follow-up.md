# BSD-010 — Seguimiento y métricas

Versión: 0.2.0 | Estado: revisión de línea base integrada — aprobación pendiente

Actor principal: candidato; los servicios externos actúan mediante adaptadores autorizados cuando corresponda. Escenarios especificados, no ejecutados.

## BEH-10-001 — Registrar seguimiento

- Requisito: RF-10-001
- Reglas: —
- Aceptación: AC-05
- Precondición: existe contexto de candidatura o entrevista.
- Entrada y acción: el candidato registra comunicación, nota, acción o feedback.
- Resultado: el registro queda vinculado al contexto y recuperable sin conexión.
- Alternativa/error: se rechaza referencia inválida; fallo de guardado no borra notas previas.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Registrar seguimiento
  @BDD-10-001-01
  Escenario: Resultado principal
    Dado existe contexto de candidatura o entrevista
    Cuando el candidato registra comunicación, nota, acción o feedback
    Entonces el registro queda vinculado al contexto y recuperable sin conexión
  @BDD-10-001-02
  Escenario: Rechazar contexto de seguimiento inexistente
    Dado existen notas previas y no existe candidatura destino
    Cuando el candidato intenta guardar nota vinculada a candidatura inexistente
    Entonces se rechaza referencia inválida y notas anteriores permanecen intactas
```

## BEH-10-002 — Calcular métricas

- Requisito: RF-10-002
- Reglas: —
- Aceptación: AC-05
- Precondición: existen candidaturas y entrevistas guardadas.
- Entrada y acción: el candidato selecciona período de informe.
- Resultado: conteos y tasas reflejan registros con rango de fechas y denominadores definidos.
- Alternativa/error: denominador cero muestra no aplicable, no porcentaje inventado.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Calcular métricas
  @BDD-10-002-01
  Escenario: Resultado principal
    Dado existen candidaturas y entrevistas guardadas
    Cuando el candidato selecciona período de informe
    Entonces conteos y tasas reflejan registros con rango de fechas y denominadores definidos
  @BDD-10-002-02
  Escenario: Mostrar tasa indefinida
    Dado existen registros guardados fuera del período seleccionado
    Cuando el candidato selecciona período con cero candidaturas
    Entonces la tasa con denominador cero se muestra como no aplicable
```

[English](../../03-behavior/BSD-010-follow-up.md)

Historial: 0.1.0 — 2026-12-16, PR #4 integrado; 0.2.0 — escenarios concretos, revisión pendiente.
