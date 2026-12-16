# BSD-008 — Entrevistas y calendario

Versión: 0.2.0 | Estado: revisión de línea base integrada — aprobación pendiente

Actor principal: candidato; los servicios externos actúan mediante adaptadores autorizados cuando corresponda. Escenarios especificados, no ejecutados.

## BEH-08-001 — Gestionar agenda de entrevistas

- Requisito: RF-08-001
- Reglas: BR-07
- Aceptación: AC-05
- Precondición: existen candidatura y etapa.
- Entrada y acción: candidato agenda, reprograma o cancela con tipo, participantes y zona horaria.
- Resultado: estado actual e historial de agenda se conservan con contexto de zona horaria.
- Alternativa/error: hora local ambigua requiere desambiguación; fecha o etapa inválida se rechaza.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Gestionar agenda de entrevistas
  @BDD-08-001-01
  Escenario: Resultado principal
    Dado existen candidatura y etapa
    Cuando candidato agenda, reprograma o cancela con tipo, participantes y zona horaria
    Entonces estado actual e historial de agenda se conservan con contexto de zona horaria
  @BDD-08-001-02
  Escenario: Desambiguar hora local de entrevista
    Dado existen candidatura y etapa de entrevista
    Cuando el candidato agenda entrevista a las 01:30 del 2026-11-01 en America/Toronto sin elegir desplazamiento UTC
    Entonces la aplicación solicita desambiguación y no guarda instante ambiguo
```

## BEH-08-002 — Entregar recordatorio local

- Requisito: RF-08-002
- Reglas: —
- Aceptación: AC-05
- Precondición: entrevista agendada tiene recordatorio y permiso de plataforma.
- Entrada y acción: vence recordatorio mientras runtime compatible disponible.
- Resultado: se intenta notificación local y registra resultado detectable; historial conservado.
- Alternativa/error: permiso denegado o entrega omitida detectable se muestra; entrega con app cerrada no garantizada.
- Error numérico: asignación pendiente en catálogo técnico; no exponer detalles internos.

```gherkin
# language: es
Característica: Entregar recordatorio local
  @BDD-08-002-01
  Escenario: Resultado principal
    Dado entrevista agendada tiene recordatorio y permiso de plataforma
    Cuando vence recordatorio mientras runtime compatible disponible
    Entonces se intenta notificación local y registra resultado detectable; historial conservado
  @BDD-08-002-02
  Escenario: Informar permiso de recordatorio denegado
    Dado vence recordatorio agendado y el sistema operativo deniega permiso de notificación
    Cuando el sistema operativo deniega permiso de notificación al vencer el recordatorio
    Entonces se muestra fallo de entrega detectable y se conserva historial
```

[English](../../03-behavior/BSD-008-interviews.md)

Historial: 0.1.0 — 2026-12-16, PR #4 integrado; 0.2.0 — escenarios concretos, revisión pendiente.
