# BSD-006 — Empresas y contactos

Versión: 0.1.0 | Estado: borrador — revisión requerida

Actor principal: candidato; los servicios externos actúan mediante adaptadores autorizados cuando corresponda. Escenarios especificados, no ejecutados.

## BEH-06-001 — Gestionar relaciones

- Requisito: RF-06-001
- Reglas: —
- Aceptación: AC-04
- Precondición: candidato tiene información de organización o reclutador.
- Entrada y acción: candidato guarda organización, contacto y canales teléfono/correo vinculados a vacante o candidatura.
- Resultado: registros y vínculos contextuales son recuperables y editables.
- Alternativa/error: canal inválido o destino inexistente se rechaza sin relación huérfana.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Gestionar relaciones
  @BDD-06-001-01
  Escenario: Resultado principal
    Dado candidato tiene información de organización o reclutador
    Cuando candidato guarda organización, contacto y canales teléfono/correo vinculados a vacante o candidatura
    Entonces registros y vínculos contextuales son recuperables y editables
  @BDD-06-001-02
  Escenario: Alternativa o fallo
    Dado candidato tiene información de organización o reclutador
    Cuando ocurre la condición alternativa o de fallo descrita
    Entonces canal inválido o destino inexistente se rechaza sin relación huérfana
```

[English](../../03-behavior/BSD-006-relationships.md)
