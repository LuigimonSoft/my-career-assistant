# PRD-001 — Requisitos funcionales

Versión: 0.1.0 | Estado: línea base integrada — PR #2

Los IDs se agrupan por capacidad MVP; los escenarios de verificación se amplían en BSD/TSD.

## MVP-F01 — Perfil

| ID | Requisito |
|---|---|
| RF-01-001 | Crear y editar experiencia, educación, habilidades e idiomas; conservar hechos confirmados por el usuario. |
| RF-01-002 | Permitir corregir y eliminar registros; advertir sobre versiones de CV dependientes sin modificar silenciosamente instantáneas enviadas. |

## MVP-F02 — CV y ATS

| ID | Requisito |
|---|---|
| RF-02-001 | Crear y editar CV a partir de hechos del perfil; admitir variantes por oferta y revisión explícita. |
| RF-02-002 | Versionar y exportar CV en formato admitido; conservar la versión exacta enviada. |
| RF-02-003 | Informar compatibilidad ATS estimada, palabras clave faltantes y problemas de formato con explicaciones, sin garantizar superar ATS. |

## MVP-F03 — JDE

| ID | Requisito |
|---|---|
| RF-03-001 | Buscar al menos un proveedor autorizado con criterios del usuario; permitir importación manual. |
| RF-03-002 | Normalizar publicaciones conservando fuente, identificador externo si existe, URL, hechos originales y fecha de observación. |
| RF-03-003 | Informar errores por proveedor y resultados parciales; reintentar sin crear duplicados. |

## MVP-F04 — JISI

| ID | Requisito |
|---|---|
| RF-04-001 | Identificar vacantes canónicas entre fuentes con evidencia adicional al título; conservar cada publicación por separado. |
| RF-04-002 | Exponer coincidencias ambiguas a revisión humana; permitir unión y separación reversibles con historial. |
| RF-04-003 | Identificar fuente original probable con evidencia e incertidumbre; distinguir empleador, publicador directo y agencias competidoras. |
| RF-04-004 | Comparar vías directas y agencias usando remuneración, condiciones y procedencia conocidas; mostrar datos ausentes o contradictorios. |
| RF-04-005 | La ingestión repetida de la misma observación debe ser idempotente; conservar cambios y procedencia. |

## MVP-F05 — Compatibilidad

| ID | Requisito |
|---|---|
| RF-05-001 | Explicar ajuste perfil-vacante, carencias obligatorias e información desconocida; permitir revisión sin rechazo automático. |

## MVP-F06 — Empresas y contactos

| ID | Requisito |
|---|---|
| RF-06-001 | Gestionar organizaciones y contactos con teléfonos/correos y relaciones con vacantes o candidaturas. |

## MVP-F07 — Candidaturas

| ID | Requisito |
|---|---|
| RF-07-001 | Crear candidatura vinculada a vacante y vía elegida; evitar duplicados accidentales sin impedir vías legítimas distintas. |
| RF-07-002 | Configurar etapas y registrar transiciones con fechas y referencias históricas al CV enviado. |

## MVP-F08 — Entrevistas y calendario

| ID | Requisito |
|---|---|
| RF-08-001 | Agendar, reprogramar y cancelar entrevistas con etapa, tipo, participantes, zona horaria y estado. |
| RF-08-002 | Proporcionar recordatorios locales y conservar historial; mostrar recordatorios omitidos o fallidos cuando sea detectable. |

## MVP-F09 — Preparación

| ID | Requisito |
|---|---|
| RF-09-001 | Preparar discursos editables, preguntas técnicas y conductuales, respuestas y notas vinculadas a entrevista o vacante. |
| RF-09-002 | Ofrecer IA opcional con consentimiento y revisión humana; mantener alternativas manuales y nunca inventar experiencia. |

## MVP-F10 — Seguimiento

| ID | Requisito |
|---|---|
| RF-10-001 | Registrar comunicaciones manuales, notas, acciones de seguimiento y retroalimentación con vínculos contextuales. |
| RF-10-002 | Mostrar métricas básicas de candidaturas y entrevistas derivadas de registros, con rango de fechas y denominadores definidos. |

## MVP-F11 — Fundamentos

| ID | Requisito |
|---|---|
| RF-11-001 | Devolver códigos numéricos estables y mensajes seguros localizados; separar detalles técnicos. |
| RF-11-002 | Registrar logs estructurados sin datos sensibles e historial de auditoría de cambios relevantes. |
| RF-11-003 | Admitir EN/ES/FR, detectar idioma del sistema/navegador, respetar preferencia explícita admitida y usar inglés como respaldo. |

[English](../../01-prd/PRD-001-functional-requirements.md)

Historial: 0.1.0 — 2026-12-16, PR #2 (integrado; estado actualizado en revisión de gobernanza, sin cambio de requisitos).
