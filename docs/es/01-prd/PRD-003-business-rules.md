# PRD-003 — Reglas de negocio

Versión: 0.1.0 | Estado: línea base integrada — PR #2

| ID | Requisitos | Regla |
|---|---|---|
| BR-01 | RF-01-001, RF-02-001, RF-09-002 | Nunca inventar hechos del candidato; sugerencias IA requieren revisión explícita. |
| BR-02 | RF-02-002, RF-07-002 | Instantáneas de CV enviado e historial de etapas no se sobrescriben silenciosamente. |
| BR-03 | RF-04-001, RF-04-005 | Una vacante canónica puede tener muchas publicaciones; título solo no basta; reintentos idempotentes. |
| BR-04 | RF-04-002, RF-04-003, RF-04-004 | Identidad y fuente original conservan evidencia e incertidumbre; agencia no equivale a empleador; no inferir condiciones desconocidas. |
| BR-05 | RF-04-002 | Correcciones de identidad conservan auditoría y no dejan candidaturas huérfanas silenciosamente. |
| BR-06 | RF-07-001 | Candidatura refiere a vía elegida; avisos de duplicados no impiden vías legítimas distintas. |
| BR-07 | RF-08-001 | Entrevistas conservan zona horaria; cancelaciones y reprogramaciones conservan historial. |
| BR-08 | RF-11-001, RF-11-003 | Códigos numéricos estables entre idiomas; idiomas no admitidos usan inglés. |
| BR-09 | RF-03-001, RF-03-003 | Fallo de proveedor no elimina resultados exitosos ni permite adquisición no autorizada. |
| BR-10 | RF-09-002, RF-11-002 | Sin transferencia opcional a IA remota sin consentimiento; logs excluyen contenido sensible. |

[English](../../01-prd/PRD-003-business-rules.md)

Historial: 0.1.0 — 2026-12-16, PR #2 (integrado; estado actualizado en revisión de gobernanza, sin cambio de requisitos).
