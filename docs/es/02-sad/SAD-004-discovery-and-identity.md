# SAD-004 — Descubrimiento e identidad de ofertas

Versión: 0.1.0 | Estado: línea base integrada — PR #3

## Flujo JDE
Puerto proveedor autorizado -> recuperación cancelable con límite de tasa -> normalización -> persistir observación mediante caso de uso JISI -> devolver resultado por proveedor. Importación manual sigue misma normalización. Conservar URL original, ID externo si existe, fecha, hechos de fuente y procedencia. Distinguir ausente de vacío. Fallo proveedor no descarta resultados exitosos. No se presupone automatización LinkedIn/Indeed.
## Flujo JISI
```mermaid
flowchart TD
 A[Observación normalizada] --> B{Ya procesada?}
 B -->|Sí| C[Devolver resultado existente]
 B -->|No| D[Buscar vacantes candidatas]
 D --> E[Evaluar evidencia y conflictos]
 E --> F{Decisión}
 F -->|Coincidencia confiable| G[Vincular publicación]
 F -->|Distinta| H[Crear vacante canónica]
 F -->|Ambigua| I[Persistir elemento de revisión]
 G --> J[Persistencia atómica y auditoría]
 H --> J
 I --> J
```
Evidencia incluye empleador/referencia requisición, ubicación, título, descripción y fechas si existen; título solo nunca basta. Umbrales propuestos deben calibrarse con datos sintéticos etiquetados y revisarse; no inventar precisión de confianza. Separar vacante canónica, publicación y versión observación. Elemento de revisión puede existir sin identidad canónica confirmada. Unión/separación conserva decisiones anteriores, vínculos y referencias de candidaturas; correcciones ambiguas requieren confirmación.
## Origen y agencias
Registrar publicador, empleador y agencia como roles distintos; fuente original es hipótesis respaldada por evidencia, no garantizada por primera observación. Comparar salario/condiciones conocidas con moneda, período y procedencia; datos desconocidos/contradictorios explícitos. Sin selección ni candidatura automática. Compatibilidad consume vacante canónica, evidencia y carencias obligatorias, no duplicados de proveedores.
## Verificación
RF-03-001, RF-03-002, RF-03-003, RF-04-001, RF-04-002, RF-04-003, RF-04-004, RF-04-005, RF-05-001. Probar reintentos duplicados, ingestión concurrente, mismo título distintos puestos, coincidencias ambiguas, agencias contradictorias, corrección reversible y fallo parcial proveedor.

[English](../../02-sad/SAD-004-discovery-and-identity.md)

Historial: 0.1.0 — 2026-12-16, PR #3 (integrado; estado actualizado en revisión de gobernanza, sin cambio de requisitos).
