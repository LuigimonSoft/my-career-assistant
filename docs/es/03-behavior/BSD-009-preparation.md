# BSD-009 — Preparación de entrevistas

Versión: 0.2.0 | Estado: revisión de línea base integrada — aprobación pendiente

Actor principal: candidato; los servicios externos actúan mediante adaptadores autorizados cuando corresponda. Escenarios especificados, no ejecutados.

## BEH-09-001 — Preparar materiales de entrevista

- Requisito: RF-09-001
- Reglas: —
- Aceptación: AC-05
- Precondición: existe entrevista o vacante.
- Entrada y acción: candidato edita discurso, preguntas técnicas y conductuales, respuestas y notas.
- Resultado: materiales se guardan con contexto y siguen editables offline.
- Alternativa/error: contexto ausente se rechaza; borradores locales sobreviven fallo remoto.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Preparar materiales de entrevista
  @BDD-09-001-01
  Escenario: Resultado principal
    Dado existe entrevista o vacante
    Cuando candidato edita discurso, preguntas técnicas y conductuales, respuestas y notas
    Entonces materiales se guardan con contexto y siguen editables offline
  @BDD-09-001-02
  Escenario: Conservar borradores con contexto inválido
    Dado existe borrador local y no existe entrevista o vacante seleccionada
    Cuando el candidato intenta guardar notas de preparación para entrevista o vacante inexistente
    Entonces se rechaza contexto inválido y se conservan borradores locales existentes
```

## BEH-09-002 — Solicitar ayuda IA opcional

- Requisito: RF-09-002
- Reglas: BR-01, BR-10
- Aceptación: AC-06
- Precondición: candidato revisó datos mínimos propuestos.
- Entrada y acción: candidato concede o deniega consentimiento y solicita preparación.
- Resultado: con consentimiento sugerencias editables requieren revisión; sin consentimiento funciona preparación manual y no se envían datos del candidato.
- Alternativa/error: fallo proveedor conserva borrador; afirmaciones no sustentadas no se aceptan como hechos confirmados.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Solicitar ayuda IA opcional
  @BDD-09-002-01
  Escenario: Resultado principal
    Dado candidato revisó datos mínimos propuestos
    Cuando candidato concede o deniega consentimiento y solicita preparación
    Entonces con consentimiento sugerencias editables requieren revisión; sin consentimiento funciona preparación manual y no se envían datos del candidato
  @BDD-09-002-02
  Escenario: Conservar borrador tras timeout de IA
    Dado el candidato tiene borrador local y revisó datos mínimos propuestos
    Cuando el proveedor IA agota tiempo de espera tras consentimiento del candidato sobre datos revisados
    Entonces borrador local sigue disponible y no se confirma afirmación no sustentada
```

[English](../../03-behavior/BSD-009-preparation.md)

Historial: 0.1.0 — 2026-12-16, PR #4 integrado; 0.2.0 — escenarios concretos, revisión pendiente.
