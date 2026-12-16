# SAD-007 — Decisiones y trazabilidad

Versión: 0.2.0 | Estado: línea base integrada; revisión documental pendiente

## Registro ADR propuesto
| ID | Decisión | Alternativa / consecuencia |
|---|---|---|
| [ADR-001](../adr/ADR-001-modular-monolith.md) | Monolito modular, fronteras hexagonales | Microservicios diferidos; despliegue local simple, exigir límites en CI. |
| [ADR-002](../adr/ADR-002-tauri-leptos-tokio.md) | IPC Tauri + Leptos WASM, Tokio nativo | Alternativa UI nativa; validar puente y async compatible navegador. |
| [ADR-003](../adr/ADR-003-persistence-contracts.md) | SQLite local, contratos repositorio PostgreSQL | Rechazar SQL directo en casos de uso; trabajo compatibilidad adaptadores. |
| [ADR-004](../adr/ADR-004-rquery-orm-poc.md) | Prueba de concepto rquery-orm antes de adopción | Extender ORM o adaptador temporal si faltan capacidades; aprobación propietario. |
| [ADR-005](../adr/ADR-005-jde-jisi-boundaries.md) | Separar adquisición JDE e identidad JISI | Rechazar tabla plana única; complejidad procedencia y revisión. |
| [ADR-006](../adr/ADR-006-errors-logs-i18n.md) | Errores numéricos tipados, logs estructurados, EN/ES/FR | Rechazar errores crudos; mantener catálogo y registro. |
| [ADR-007](../adr/ADR-007-optional-ai.md) | IA opcional consentida, alternativa manual | Rechazar IA obligatoria; núcleo offline sin dependencia remota. |
| [ADR-008](../adr/ADR-008-transactions-history.md) | Transacciones explícitas e instantáneas enviadas inmutables | Rechazar sobrescritura sin rastreo; política eliminación abierta. |
Todos ADR propuestos, no aprobaciones de implementación. Los registros MADR individuales se mantienen en el [índice ADR](../adr/README.md).
## Trazabilidad
| Requisito | Cobertura SAD |
|---|---|
| RF-01-001, RF-01-002, RF-02-001, RF-02-002, RF-02-003 | SAD-002, SAD-003 |
| RF-03-001, RF-03-002, RF-03-003, RF-04-001, RF-04-002, RF-04-003, RF-04-004, RF-04-005, RF-05-001 | SAD-002, SAD-004 |
| RF-06-001, RF-07-001, RF-07-002, RF-08-001, RF-08-002, RF-09-001, RF-09-002, RF-10-001, RF-10-002 | SAD-002, SAD-003, SAD-005, SAD-006 |
| RF-11-001, RF-11-002, RF-11-003 | SAD-005 |
| RNF-01, RNF-02, RNF-03 | SAD-003 |
| RNF-04, RNF-05, RNF-06, RNF-07, RNF-10 | SAD-005 |
| RNF-08, RNF-09, RNF-11 | SAD-001, SAD-002, SAD-006 |
| RNF-12 | SAD-004, SAD-006 |
## Riesgos y siguientes pasos
Carencias ORM -> prueba concepto; falsas uniones identidad -> revisión/evidencia/corrección reversible; restricciones proveedores -> ingestión autorizada/manual; recordatorios offline -> prueba plataforma; privacidad IA -> consentimiento/minimización; divergencia traducción -> revisión bilingüe semántica, no solo IDs. Después BSD amplía comportamiento, DBD demuestra 5FN, TDD-SPEC define métodos/propiedades exactos, TSD define verificación ejecutable, RTM completa trazabilidad bidireccional.

[English](../../02-sad/SAD-007-decisions-and-traceability.md)

Historial: 0.1.0 — 2026-12-16, PR #3 (integrado); 0.2.0 — 2026-12-16, revisión de gobernanza pendiente de aprobación. Licencia: propietaria provisional.
