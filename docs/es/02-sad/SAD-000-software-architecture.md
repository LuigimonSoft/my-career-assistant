# SAD-000 — Arquitectura de software

Versión: 0.2.0 | Estado: línea base integrada; revisión documental pendiente

## Alcance y motivadores
Base: [MVP-001](../00-mvp/MVP-001-scope.md), [PRD](../01-prd/PRD-000-product-requirements.md), [ENG-010](../10-engineering/ENG-010-quality-gates.md). El MVP es una aplicación local de escritorio; web, móvil y sincronización son objetivos futuros, no capacidades entregadas.
## Estilo arquitectónico
Monolito modular propuesto con contextos delimitados DDD, arquitectura limpia y puertos/adaptadores hexagonales. Dominio posee invariantes; aplicación orquesta casos de uso; infraestructura implementa puertos; presentación invoca comandos de aplicación mediante IPC Tauri. Dominio no depende de Tauri, Tokio, controladores de BD ni UI. Runtime nativo usa Tokio; WASM del navegador usa mecanismos asíncronos compatibles con navegador, no E/S Tokio nativa.
## Vistas
Los documentos complementarios incluyen vistas de contexto/contenedores/componentes, despliegue, datos, JDE/JISI, aspectos transversales y verificación. Son propuestas de diseño; no implican implementación.
## Decisiones
Consultar SAD-007 para ADR propuestos, riesgos y mapeo de requisitos. Proveedor, formato de exportación, proveedor IA, compatibilidad ORM, licencia y secuencia de validación de plataformas siguen abiertos.

## Documentos
- [Contexto y contenedores](SAD-001-context-and-containers.md)
- [Dominio y componentes](SAD-002-domain-and-components.md)
- [Datos y persistencia](SAD-003-data-and-persistence.md)
- [Descubrimiento e identidad de ofertas](SAD-004-discovery-and-identity.md)
- [Servicios transversales](SAD-005-cross-cutting-services.md)
- [Ejecución y calidad](SAD-006-runtime-and-quality.md)
- [Decisiones y trazabilidad](SAD-007-decisions-and-traceability.md)

[English](../../02-sad/SAD-000-software-architecture.md)

Historial: 0.1.0 — 2026-12-16, PR #3 (integrado); 0.2.0 — 2026-12-16, revisión de gobernanza pendiente de aprobación. Licencia: propietaria provisional.
