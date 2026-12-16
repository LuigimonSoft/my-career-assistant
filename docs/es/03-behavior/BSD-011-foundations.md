# BSD-011 — Fundamentos

Versión: 0.2.0 | Estado: revisión de línea base integrada — aprobación pendiente

Actor principal: candidato; los servicios externos actúan mediante adaptadores autorizados cuando corresponda. Escenarios especificados, no ejecutados.

## BEH-11-001 — Devolver errores seguros

- Requisito: RF-11-001
- Reglas: BR-08
- Aceptación: AC-07
- Precondición: ocurre fallo conocido.
- Entrada y acción: la aplicación informa fallo entre fronteras.
- Resultado: se devuelven código numérico estable, mensaje seguro localizado e ID de correlación; diagnóstico separado.
- Alternativa/error: fallo interno desconocido se mapea a respaldo seguro sin SQL crudo ni datos de proveedor.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Devolver errores seguros
  @BDD-11-001-01
  Escenario: Resultado principal
    Dado ocurre fallo conocido
    Cuando la aplicación informa fallo entre fronteras
    Entonces se devuelven código numérico estable, mensaje seguro localizado e ID de correlación; diagnóstico separado
  @BDD-11-001-02
  Escenario: Redactar errores internos inesperados
    Dado ocurre fallo interno inesperado
    Cuando una excepción inesperada de BD contiene SQL crudo y llega a frontera de aplicación
    Entonces se devuelve error seguro de respaldo sin SQL crudo ni datos proveedor
```

## BEH-11-002 — Auditar y diagnosticar

- Requisito: RF-11-002
- Reglas: BR-10
- Aceptación: AC-06
- Precondición: ocurre cambio relevante o fallo.
- Entrada y acción: la aplicación confirma o informa fallo.
- Resultado: log diagnóstico estructurado sin datos sensibles; cambio relevante exitoso tiene auditoría.
- Alternativa/error: transacción fallida no deja auditoría de éxito; sin CV, notas, teléfonos, correos ni tokens en diagnóstico.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Auditar y diagnosticar
  @BDD-11-002-01
  Escenario: Resultado principal
    Dado ocurre cambio relevante o fallo
    Cuando la aplicación confirma o informa fallo
    Entonces log diagnóstico estructurado sin datos sensibles; cambio relevante exitoso tiene auditoría
  @BDD-11-002-02
  Escenario: Redactar diagnóstico de transacción fallida
    Dado hay cambio relevante en curso
    Cuando una transacción de escritura que contiene correo del candidato falla antes de confirmarse
    Entonces no existe auditoría de éxito y logs no contienen correo ni datos sensibles
```

## BEH-11-003 — Seleccionar idioma

- Requisito: RF-11-003
- Reglas: BR-08
- Aceptación: AC-07
- Precondición: preferencias de idioma del sistema o navegador disponibles.
- Entrada y acción: la aplicación inicia o usuario fija preferencia explícita admitida.
- Resultado: mensajes EN/ES/FR siguen preferencia explícita, luego preferencias admitidas ordenadas y respaldo inglés; código de error intacto.
- Alternativa/error: idioma no admitido usa inglés si no hay preferencia admitida; formato regional separado.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Seleccionar idioma
  @BDD-11-003-01
  Escenario: Resultado principal
    Dado preferencias de idioma del sistema o navegador disponibles
    Cuando la aplicación inicia o usuario fija preferencia explícita admitida
    Entonces mensajes EN/ES/FR siguen preferencia explícita, luego preferencias admitidas ordenadas y respaldo inglés; código de error intacto
  @BDD-11-003-02
  Escenario: Usar inglés como respaldo
    Dado solo hay preferencias de idioma no admitidas y no existe preferencia explícita
    Cuando la aplicación inicia solo con preferencias de idioma no admitidas y sin preferencia explícita
    Entonces se usan mensajes ingleses y código numérico permanece intacto
```

[English](../../03-behavior/BSD-011-foundations.md)

Historial: 0.1.0 — 2026-12-16, PR #4 integrado; 0.2.0 — escenarios concretos, revisión pendiente.
