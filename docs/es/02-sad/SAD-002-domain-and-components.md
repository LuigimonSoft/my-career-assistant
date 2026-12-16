# SAD-002 — Dominio y componentes

Versión: 0.1.0 | Estado: línea base integrada — PR #3

## Contextos delimitados y propiedad
| Contexto | Posee | Requisitos |
|---|---|---|
| Perfil | Hechos del candidato y revisiones | RF-01-001, RF-01-002 |
| CV/ATS | Versiones de CV, exportaciones, análisis | RF-02-001, RF-02-002, RF-02-003 |
| Descubrimiento (JDE) | Consultas, ejecuciones, observaciones normalizadas | RF-03-001, RF-03-002, RF-03-003 |
| Identidad (JISI) | Vacantes canónicas, evidencia, vínculos de publicaciones y comparaciones de vías | RF-04-001, RF-04-002, RF-04-003, RF-04-004, RF-04-005 |
| Compatibilidad | Evaluaciones explicables de ajuste | RF-05-001 |
| Relaciones | Organizaciones, contactos y canales | RF-06-001 |
| Candidaturas | Vía, historial de etapas, referencia CV enviado | RF-07-001, RF-07-002 |
| Entrevistas | Agenda, participantes, recordatorios, historial | RF-08-001, RF-08-002 |
| Preparación | Discursos, preguntas, notas, sugerencias IA | RF-09-001, RF-09-002 |
| Seguimiento | Comunicaciones, feedback, acciones, métricas | RF-10-001, RF-10-002 |
| Fundamentos | Errores, diagnóstico, auditoría y servicios de idioma | RF-11-001, RF-11-002, RF-11-003 |
## Workspace propuesto
`apps/desktop` (raíz de composición Tauri), `apps/ui` (Leptos WASM), `crates/mca-contracts` (DTO serializables de frontera), `crates/mca-domain` (módulos de contexto), `crates/mca-application` (casos de uso y puertos), `crates/mca-persistence` (adaptadores), `crates/mca-jde` (adaptadores proveedores), `crates/mca-jisi` (implementación política identidad), `crates/mca-platform` (adaptadores SO). Invariantes JISI pertenecen al dominio; su crate de políticas implementa puertos de dominio/aplicación, no una segunda fuente de verdad.
## Regla de dependencias
UI depende solo de contratos. Composición nativa depende de aplicación y adaptadores. Aplicación depende de dominio y contratos; infraestructura depende de puertos de aplicación y tipos de dominio. Escrituras entre contextos pasan por servicios propietarios; referencias usan IDs tipados. Aplicación orquesta operaciones atómicas entre contextos; sin dependencias circulares entre crates. Métodos y propiedades exactos pertenecen a TDD-SPEC.

[English](../../02-sad/SAD-002-domain-and-components.md)

Historial: 0.1.0 — 2026-12-16, PR #3 (integrado; estado actualizado en revisión de gobernanza, sin cambio de requisitos).
