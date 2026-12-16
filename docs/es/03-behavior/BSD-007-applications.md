# BSD-007 — Candidaturas

Versión: 0.1.0 | Estado: borrador — revisión requerida

Actor principal: candidato; los servicios externos actúan mediante adaptadores autorizados cuando corresponda. Escenarios especificados, no ejecutados.

## BEH-07-001 — Registrar vía de candidatura

- Requisito: RF-07-001
- Reglas: BR-06
- Aceptación: AC-04
- Precondición: existen vacante canónica y vía seleccionada.
- Entrada y acción: candidato registra candidatura.
- Resultado: candidatura referencia vacante y vía; vías legítimas distintas pueden coexistir.
- Alternativa/error: duplicado de misma vía se señala y no se crea silenciosamente.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Registrar vía de candidatura
  @BDD-07-001-01
  Escenario: Resultado principal
    Dado existen vacante canónica y vía seleccionada
    Cuando candidato registra candidatura
    Entonces candidatura referencia vacante y vía; vías legítimas distintas pueden coexistir
  @BDD-07-001-02
  Escenario: Alternativa o fallo
    Dado existen vacante canónica y vía seleccionada
    Cuando ocurre la condición alternativa o de fallo descrita
    Entonces duplicado de misma vía se señala y no se crea silenciosamente
```

## BEH-07-002 — Registrar historial de etapas

- Requisito: RF-07-002
- Reglas: BR-02
- Aceptación: AC-04
- Precondición: existen candidatura y etapas configuradas.
- Entrada y acción: candidato registra envío o transición de etapa.
- Resultado: se conservan historial fechado y referencia exacta de CV enviado.
- Alternativa/error: etapa o referencia CV inválida se rechaza; historial no se sobrescribe.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Registrar historial de etapas
  @BDD-07-002-01
  Escenario: Resultado principal
    Dado existen candidatura y etapas configuradas
    Cuando candidato registra envío o transición de etapa
    Entonces se conservan historial fechado y referencia exacta de CV enviado
  @BDD-07-002-02
  Escenario: Alternativa o fallo
    Dado existen candidatura y etapas configuradas
    Cuando ocurre la condición alternativa o de fallo descrita
    Entonces etapa o referencia CV inválida se rechaza; historial no se sobrescribe
```

[English](../../03-behavior/BSD-007-applications.md)
