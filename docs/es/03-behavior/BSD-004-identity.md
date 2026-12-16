# BSD-004 — Identidad e inteligencia de fuentes

Versión: 0.2.0 | Estado: revisión de línea base integrada — aprobación pendiente

Actor principal: candidato; los servicios externos actúan mediante adaptadores autorizados cuando corresponda. Escenarios especificados, no ejecutados.

## BEH-04-001 — Resolver identidad de vacante

- Requisito: RF-04-001
- Reglas: BR-03
- Aceptación: AC-02
- Precondición: dos publicaciones comparten evidencia corroborante de empleador y requisición.
- Entrada y acción: JISI evalúa ambas.
- Resultado: una vacante canónica vincula dos publicaciones separadas.
- Alternativa/error: mismo título solo no permite unión automática; evidencia conflictiva provoca decisión distinta o revisión.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Resolver identidad de vacante
  @BDD-04-001-01
  Escenario: Resultado principal
    Dado dos publicaciones comparten evidencia corroborante de empleador y requisición
    Cuando JISI evalúa ambas
    Entonces una vacante canónica vincula dos publicaciones separadas
  @BDD-04-001-02
  Escenario: No fusionar solo por título
    Dado dos publicaciones tienen mismo título pero identificadores de requisición distintos
    Cuando JISI evalúa dos publicaciones con mismo título pero identificadores de requisición de empleadores distintos
    Entonces no se fusionan automáticamente y se registra decisión distinta o de revisión
```

## BEH-04-002 — Revisar y corregir identidad

- Requisito: RF-04-002
- Reglas: BR-04, BR-05
- Aceptación: AC-03
- Precondición: existe coincidencia ambigua o decisión previa de identidad.
- Entrada y acción: candidato revisa evidencia y confirma unión o separación.
- Resultado: corrección auditada, decisiones previas conservadas y referencias de candidaturas válidas o reasignadas explícitamente.
- Alternativa/error: mapeo de candidaturas sin resolver bloquea corrección; cancelar no cambia nada.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Revisar y corregir identidad
  @BDD-04-002-01
  Escenario: Resultado principal
    Dado existe coincidencia ambigua o decisión previa de identidad
    Cuando candidato revisa evidencia y confirma unión o separación
    Entonces corrección auditada, decisiones previas conservadas y referencias de candidaturas válidas o reasignadas explícitamente
  @BDD-04-002-02
  Escenario: Bloquear separación con referencias sin resolver
    Dado una decisión previa de identidad tiene candidatura vinculada
    Cuando el candidato intenta separar sin asignar una candidatura a una vacante resultante
    Entonces se bloquea la separación y referencias de candidaturas permanecen intactas
```

## BEH-04-003 — Inferir fuente original

- Requisito: RF-04-003
- Reglas: BR-04
- Aceptación: AC-03
- Precondición: publicador directo y agencias tienen evidencia de fuente.
- Entrada y acción: candidato solicita análisis de origen.
- Resultado: origen probable se muestra con evidencia e incertidumbre; empleador, publicador y agencias tienen roles distintos.
- Alternativa/error: primera observación sola es insuficiente; ausencia de evidencia produce origen desconocido.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Inferir fuente original
  @BDD-04-003-01
  Escenario: Resultado principal
    Dado publicador directo y agencias tienen evidencia de fuente
    Cuando candidato solicita análisis de origen
    Entonces origen probable se muestra con evidencia e incertidumbre; empleador, publicador y agencias tienen roles distintos
  @BDD-04-003-02
  Escenario: Informar origen desconocido
    Dado solo existen fechas de observación de dos publicaciones
    Cuando el candidato solicita análisis de origen cuando solo existen fechas de observación
    Entonces se muestra origen desconocido en vez de inferirlo de primera fecha
```

## BEH-04-004 — Comparar vías de candidatura

- Requisito: RF-04-004
- Reglas: BR-04
- Aceptación: AC-03
- Precondición: varias vías tienen remuneración o condiciones distintas.
- Entrada y acción: candidato abre comparación de vías.
- Resultado: condiciones conocidas muestran moneda, período y procedencia; valores desconocidos o contradictorios explícitos.
- Alternativa/error: sin selección automática de vía ni remuneración inventada.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Comparar vías de candidatura
  @BDD-04-004-01
  Escenario: Resultado principal
    Dado varias vías tienen remuneración o condiciones distintas
    Cuando candidato abre comparación de vías
    Entonces condiciones conocidas muestran moneda, período y procedencia; valores desconocidos o contradictorios explícitos
  @BDD-04-004-02
  Escenario: Conservar salario desconocido
    Dado existen dos vías y solo una declara salario
    Cuando el candidato compara una vía sin salario con otra con salario declarado
    Entonces se muestra salario desconocido y no se selecciona vía automáticamente
```

## BEH-04-005 — Ingestión idempotente

- Requisito: RF-04-005
- Reglas: BR-03
- Aceptación: AC-02
- Precondición: una observación ya fue confirmada.
- Entrada y acción: misma observación se envía de nuevo, incluidos reintentos concurrentes.
- Resultado: se devuelve resultado existente sin duplicar observación; observación modificada se conserva separadamente.
- Alternativa/error: fallo transaccional no deja cambio parcial de identidad ni auditoría.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Ingestión idempotente
  @BDD-04-005-01
  Escenario: Resultado principal
    Dado una observación ya fue confirmada
    Cuando misma observación se envía de nuevo, incluidos reintentos concurrentes
    Entonces se devuelve resultado existente sin duplicar observación; observación modificada se conserva separadamente
  @BDD-04-005-02
  Escenario: Revertir cambios de identidad
    Dado se está persistiendo una observación nueva en transacción de identidad y auditoría
    Cuando se inyecta fallo de persistencia antes de confirmar transacción de identidad y auditoría
    Entonces no se confirma cambio parcial de identidad ni auditoría
```

[English](../../03-behavior/BSD-004-identity.md)

Historial: 0.1.0 — 2026-12-16, PR #4 integrado; 0.2.0 — escenarios concretos, revisión pendiente.
