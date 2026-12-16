# BSD-007 — Candidaturas

Versión: 0.2.0 | Estado: revisión de línea base integrada — aprobación pendiente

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
  Escenario: Advertir candidatura duplicada
    Dado ya existe candidatura para vacante y vía seleccionada
    Cuando el candidato intenta registrar segunda candidatura para misma vacante y vía
    Entonces se muestra aviso de duplicado y no se crea segunda candidatura silenciosamente
```

## BEH-07-002 — Configurar etapas y registrar historial

- Requisito: RF-07-002
- Reglas: BR-02
- Aceptación: AC-04
- Precondición: el candidato puede editar la configuración de etapas; para registrar una transición debe existir una candidatura.
- Entrada y acción: el candidato crea, renombra o reordena etapas, guarda la configuración y registra un envío o transición a una etapa válida.
- Resultado: la configuración guardada puede recuperarse tras reiniciar y las etapas están disponibles para las candidaturas; se conservan el historial fechado y la referencia exacta al CV enviado.
- Alternativa/error: una configuración con nombre de etapa vacío o una transición con etapa o referencia de CV inexistente se rechaza sin modificar la configuración válida ni sobrescribir el historial.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Configurar etapas y registrar historial
  @BDD-07-002-01
  Escenario: Registrar transición y conservar historial
    Dado que existen una candidatura y etapas configuradas
    Cuando el candidato registra un envío con una versión de CV válida y una transición a una etapa válida
    Entonces se conservan el historial fechado y la referencia exacta al CV enviado
  @BDD-07-002-02
  Escenario: Rechazar transición inválida
    Dado que existen una candidatura con historial y etapas configuradas
    Cuando el candidato solicita una transición a una etapa inexistente
    Entonces se rechaza la transición y el historial permanece intacto
  @BDD-07-002-03
  Escenario: Guardar etapas personalizadas
    Dado que el candidato puede editar la configuración de etapas
    Cuando crea una etapa llamada "Entrevista técnica", la renombra a "Evaluación técnica", la reordena y guarda
    Y reinicia la aplicación
    Entonces la etapa "Evaluación técnica" aparece en el orden guardado
    Y está disponible para seleccionar en una candidatura
  @BDD-07-002-04
  Escenario: Rechazar configuración inválida
    Dado que existe una configuración válida de etapas guardada
    Cuando el candidato intenta guardar una etapa con nombre vacío
    Entonces se rechaza el cambio y la configuración válida permanece intacta
  @BDD-07-002-05
  Escenario: Rechazar referencia de CV inválida
    Dado que existe una candidatura con historial
    Cuando el candidato registra un envío con una referencia de CV inexistente
    Entonces se rechaza el envío y el historial permanece intacto
```

[English](../../03-behavior/BSD-007-applications.md)

Historial: 0.1.0 — 2026-12-16, PR #4 integrado; 0.2.0 — escenarios concretos, revisión pendiente.
