# BSD-002 — CV y ATS

Versión: 0.1.0 | Estado: borrador — revisión requerida

Actor principal: candidato; los servicios externos actúan mediante adaptadores autorizados cuando corresponda. Escenarios especificados, no ejecutados.

## BEH-02-001 — Adaptar CV

- Requisito: RF-02-001
- Reglas: BR-01
- Aceptación: AC-01
- Precondición: existen hechos confirmados y vacante.
- Entrada y acción: candidato selecciona hechos y revisa borrador específico.
- Resultado: variante editable contiene solo hechos confirmados y cambios revisados.
- Alternativa/error: experiencia no sustentada se señala y no se confirma sin aprobación del usuario.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Adaptar CV
  @BDD-02-001-01
  Escenario: Resultado principal
    Dado existen hechos confirmados y vacante
    Cuando candidato selecciona hechos y revisa borrador específico
    Entonces variante editable contiene solo hechos confirmados y cambios revisados
  @BDD-02-001-02
  Escenario: Alternativa o fallo
    Dado existen hechos confirmados y vacante
    Cuando ocurre la condición alternativa o de fallo descrita
    Entonces experiencia no sustentada se señala y no se confirma sin aprobación del usuario
```

## BEH-02-002 — Versionar y exportar

- Requisito: RF-02-002
- Reglas: BR-02
- Aceptación: AC-01
- Precondición: existe CV revisado.
- Entrada y acción: candidato solicita exportación en formato admitido.
- Resultado: versión distinta y artefacto exportado quedan asociados; versión enviada permanece inmutable.
- Alternativa/error: exportación fallida informa fallo y no marca candidatura enviada.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Versionar y exportar
  @BDD-02-002-01
  Escenario: Resultado principal
    Dado existe CV revisado
    Cuando candidato solicita exportación en formato admitido
    Entonces versión distinta y artefacto exportado quedan asociados; versión enviada permanece inmutable
  @BDD-02-002-02
  Escenario: Alternativa o fallo
    Dado existe CV revisado
    Cuando ocurre la condición alternativa o de fallo descrita
    Entonces exportación fallida informa fallo y no marca candidatura enviada
```

## BEH-02-003 — Explicar estimación ATS

- Requisito: RF-02-003
- Reglas: —
- Aceptación: AC-01
- Precondición: existen CV y requisitos de vacante.
- Entrada y acción: candidato solicita análisis.
- Resultado: informe explica compatibilidad estimada, palabras clave faltantes y problemas de formato sin garantía.
- Alternativa/error: texto ausente de vacante se informa como evidencia insuficiente.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Explicar estimación ATS
  @BDD-02-003-01
  Escenario: Resultado principal
    Dado existen CV y requisitos de vacante
    Cuando candidato solicita análisis
    Entonces informe explica compatibilidad estimada, palabras clave faltantes y problemas de formato sin garantía
  @BDD-02-003-02
  Escenario: Alternativa o fallo
    Dado existen CV y requisitos de vacante
    Cuando ocurre la condición alternativa o de fallo descrita
    Entonces texto ausente de vacante se informa como evidencia insuficiente
```

[English](../../03-behavior/BSD-002-resume-ats.md)
