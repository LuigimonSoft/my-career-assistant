# BSD-001 — Perfil profesional

Versión: 0.1.0 | Estado: borrador — revisión requerida

Actor principal: candidato; los servicios externos actúan mediante adaptadores autorizados cuando corresponda. Escenarios especificados, no ejecutados.

## BEH-01-001 — Guardar hechos confirmados

- Requisito: RF-01-001
- Reglas: BR-01
- Aceptación: AC-01
- Precondición: El candidato tiene perfil local.
- Entrada y acción: candidato introduce experiencia, educación, habilidades e idiomas.
- Resultado: se guardan hechos válidos confirmados y se leen tras reinicio.
- Alternativa/error: fechas inválidas o campos obligatorios ausentes se rechazan sin escrituras parciales.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Guardar hechos confirmados
  @BDD-01-001-01
  Escenario: Resultado principal
    Dado El candidato tiene perfil local
    Cuando candidato introduce experiencia, educación, habilidades e idiomas
    Entonces se guardan hechos válidos confirmados y se leen tras reinicio
  @BDD-01-001-02
  Escenario: Alternativa o fallo
    Dado El candidato tiene perfil local
    Cuando el candidato introduce fecha inicial 2025-06-01 y final 2024-06-01
    Entonces se rechaza la experiencia y no se guarda registro parcial
```

## BEH-01-002 — Corregir o eliminar hechos

- Requisito: RF-01-002
- Reglas: —
- Aceptación: AC-08
- Precondición: un hecho del perfil está referenciado por un CV enviado.
- Entrada y acción: candidato solicita corrección o eliminación y confirma aviso de dependencia.
- Resultado: perfil cambia mientras instantánea enviada permanece intacta bajo política de retención vigente.
- Alternativa/error: cancelar aviso deja registros intactos; política de borrado por privacidad sigue abierta.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Corregir o eliminar hechos
  @BDD-01-002-01
  Escenario: Resultado principal
    Dado un hecho del perfil está referenciado por un CV enviado
    Cuando candidato solicita corrección o eliminación y confirma aviso de dependencia
    Entonces perfil cambia mientras instantánea enviada permanece intacta bajo política de retención vigente
  @BDD-01-002-02
  Escenario: Alternativa o fallo
    Dado un hecho del perfil está referenciado por un CV enviado
    Cuando el candidato solicita eliminar el hecho referenciado y cancela el aviso de dependencia
    Entonces el perfil y CV enviado permanecen intactos
```

[English](../../03-behavior/BSD-001-profile.md)
