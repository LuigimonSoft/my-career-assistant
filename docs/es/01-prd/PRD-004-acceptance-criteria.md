# PRD-004 — Criterios de aceptación

Versión: 0.1.0 | Estado: línea base integrada — PR #2

Escenarios de aceptación de producto, no pruebas ejecutadas. BSD/TSD completarán los casos negativos y trazabilidad detallada; los RNF se verifican también mediante PRD-002.

| ID | Requisitos | Escenario |
|---|---|---|
| AC-01 | RF-01-001, RF-02-001, RF-02-002, RF-02-003 | Dado perfil sintético, al adaptar y exportar CV, se conservan hechos, se explican estimaciones ATS y se guarda versión distinta. |
| AC-02 | RF-03-001, RF-03-002, RF-03-003, RF-04-001, RF-04-005 | Dadas dos publicaciones de una vacante, al importar y reintentar, queda una vacante canónica y publicaciones separadas sin observaciones duplicadas. |
| AC-03 | RF-04-002, RF-04-003, RF-04-004 | Dadas identidad incierta y agencias competidoras, al revisar evidencia y corregir coincidencia, se conservan incertidumbre, agencias, condiciones conocidas y auditoría. |
| AC-04 | RF-05-001, RF-06-001, RF-07-001, RF-07-002 | Dada vacante compatible y reclutador, al postular por vía elegida y cambiar etapa, quedan accesibles explicación, contacto, vía, versión CV e historial. |
| AC-05 | RF-08-001, RF-08-002, RF-09-001, RF-10-001, RF-10-002 | Dada candidatura, al agendar/reprogramar entrevista y registrar preparación y feedback, historial, recordatorios, notas y métricas reflejan registros. |
| AC-06 | RF-09-002, RF-11-002, RNF-04, RNF-06 | Dado consentimiento IA denegado, al preparar entrevista, funciona preparación manual, no se envían datos y logs no contienen datos privados. |
| AC-07 | RF-11-001, RF-11-003, RNF-07 | Dados idiomas EN/ES/FR y no admitidos, al ocurrir mismo error, código estable, mensajes localizados y respaldo inglés. |
| AC-08 | RNF-01, RNF-03, RF-01-002 | Dados cambios locales offline, al reiniciar e inyectar fallo de escritura, cambios confirmados persisten, fallidos revierten e instantáneas intactas. |

[English](../../01-prd/PRD-004-acceptance-criteria.md)

Historial: 0.1.0 — 2026-12-16, PR #2 (integrado; estado actualizado en revisión de gobernanza, sin cambio de requisitos).
