# BSD-003 — Descubrimiento de ofertas

Versión: 0.1.0 | Estado: borrador — revisión requerida

Actor principal: candidato; los servicios externos actúan mediante adaptadores autorizados cuando corresponda. Escenarios especificados, no ejecutados.

## BEH-03-001 — Descubrir o importar

- Requisito: RF-03-001
- Reglas: BR-09
- Aceptación: AC-02
- Precondición: proveedor autorizado configurado o fuente manual suministrada.
- Entrada y acción: candidato busca con criterios o importa manualmente.
- Resultado: resultados normalizados se devuelven para procesar identidad.
- Alternativa/error: proveedor no autorizado no se consulta; importación manual sigue disponible.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Descubrir o importar
  @BDD-03-001-01
  Escenario: Resultado principal
    Dado proveedor autorizado configurado o fuente manual suministrada
    Cuando candidato busca con criterios o importa manualmente
    Entonces resultados normalizados se devuelven para procesar identidad
  @BDD-03-001-02
  Escenario: Alternativa o fallo
    Dado proveedor autorizado configurado o fuente manual suministrada
    Cuando ocurre la condición alternativa o de fallo descrita
    Entonces proveedor no autorizado no se consulta; importación manual sigue disponible
```

## BEH-03-002 — Conservar procedencia

- Requisito: RF-03-002
- Reglas: —
- Aceptación: AC-02
- Precondición: se recibe publicación de fuente.
- Entrada y acción: JDE normaliza publicación.
- Resultado: se conservan fuente, URL, hechos originales, fecha de observación e ID externo si existe.
- Alternativa/error: ID ausente permanece ausente; entrada malformada se rechaza con diagnóstico seguro.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Conservar procedencia
  @BDD-03-002-01
  Escenario: Resultado principal
    Dado se recibe publicación de fuente
    Cuando JDE normaliza publicación
    Entonces se conservan fuente, URL, hechos originales, fecha de observación e ID externo si existe
  @BDD-03-002-02
  Escenario: Alternativa o fallo
    Dado se recibe publicación de fuente
    Cuando ocurre la condición alternativa o de fallo descrita
    Entonces ID ausente permanece ausente; entrada malformada se rechaza con diagnóstico seguro
```

## BEH-03-003 — Gestionar fallo parcial

- Requisito: RF-03-003
- Reglas: BR-09
- Aceptación: AC-02
- Precondición: un proveedor tiene éxito y otro falla.
- Entrada y acción: ejecución de descubrimiento termina o se reintenta.
- Resultado: resultados exitosos permanecen y fallo específico se informa; reintento no duplica observaciones.
- Alternativa/error: cancelación detiene nuevas peticiones y conserva resultados confirmados.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Gestionar fallo parcial
  @BDD-03-003-01
  Escenario: Resultado principal
    Dado un proveedor tiene éxito y otro falla
    Cuando ejecución de descubrimiento termina o se reintenta
    Entonces resultados exitosos permanecen y fallo específico se informa; reintento no duplica observaciones
  @BDD-03-003-02
  Escenario: Alternativa o fallo
    Dado un proveedor tiene éxito y otro falla
    Cuando ocurre la condición alternativa o de fallo descrita
    Entonces cancelación detiene nuevas peticiones y conserva resultados confirmados
```

[English](../../03-behavior/BSD-003-discovery.md)
