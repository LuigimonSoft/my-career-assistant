# PRD-000 — Requisitos del producto

Versión: 0.2.0 | Estado: línea base integrada; revisión documental pendiente

## Objetivo y alcance
MCA permite a una persona gestionar localmente un ciclo de búsqueda laboral, desde perfil y CV hasta descubrimiento, candidatura, entrevista y seguimiento. El usuario controla las decisiones; no se garantiza contratación ni superar ATS. Base: [MVP-001](../00-mvp/MVP-001-scope.md).

Terminología: [glosario](../GLOSSARY.md), incluidos RF (requisito funcional) y BR (regla de negocio).

## Actores
Candidato (principal); proveedor autorizado de ofertas e IA opcional (sistemas externos); reclutador y empleador (entidades registradas, no usuarios del MVP).

## Prioridad y exclusiones
Todos los RF del MVP son obligatorios salvo la disponibilidad de IA remota, que es opcional para el usuario. Se mantienen las exclusiones de MVP-001: nube multiusuario, sincronización, lanzamiento móvil, identificación de llamadas, negociación avanzada, envío automático de candidaturas y análisis avanzado de agencias. 

## Decisiones abiertas
Proveedor de ofertas autorizado inicial, formato de exportación, proveedor IA, compatibilidad ORM, secuencia de plataformas y umbrales de rendimiento. No se presume acceso a LinkedIn/Indeed. Los IDs RF de este PR se proponen por capacidad MVP; no son números de módulos de arquitectura.

## Documentos
- [PRD-001-functional-requirements.md](PRD-001-functional-requirements.md)
- [PRD-002-non-functional-requirements.md](PRD-002-non-functional-requirements.md)
- [PRD-003-business-rules.md](PRD-003-business-rules.md)
- [PRD-004-acceptance-criteria.md](PRD-004-acceptance-criteria.md)

[English](../../01-prd/PRD-000-product-requirements.md)

Historial: 0.1.0 — 2026-12-16, PR #2 (integrado); 0.2.0 — 2026-12-16, revisión de gobernanza pendiente de aprobación. Licencia: propietaria provisional.
