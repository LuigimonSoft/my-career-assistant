# BSD-008 — Entrevistas y calendario

Versión: 0.1.0 | Estado: borrador — revisión requerida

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
  Escenario: Alternativa o fallo
    Dado existen candidatura y etapa
    Cuando ocurre la condición alternativa o de fallo descrita
    Entonces hora local ambigua requiere desambiguación; fecha o etapa inválida se rechaza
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
  Escenario: Alternativa o fallo
    Dado entrevista agendada tiene recordatorio y permiso de plataforma
    Cuando ocurre la condición alternativa o de fallo descrita
    Entonces permiso denegado o entrega omitida detectable se muestra; entrega con app cerrada no garantizada
```

[English](../../03-behavior/BSD-008-interviews.md)
