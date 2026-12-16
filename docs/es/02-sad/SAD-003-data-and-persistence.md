# SAD-003 — Datos y persistencia

Versión: 0.1.0 | Estado: línea base integrada — PR #3

## Frontera de persistencia
SQLite local, PostgreSQL futuro multiusuario. Puertos repositorio y unidad de trabajo expresan operaciones de dominio, no SQL ni tipos ORM. Evaluar SQLite en rquery-orm mediante prueba de concepto: migraciones, transacciones, claves foráneas, restricciones únicas, parámetros, concurrencia, rollback y conversiones de tipos. Si faltan capacidades, extender ORM o usar adaptador temporal sujeto a aprobación.
## Modelo lógico
Separar hechos del candidato, versiones CV, publicaciones, observaciones, identidades canónicas, evidencia, vías de candidatura, candidaturas, historial etapas, entrevistas, contactos y auditoría. Relaciones muchos a muchos explícitas. No afirmar 5FN hasta que DBD demuestre claves candidatas, dependencias funcionales/multivaluadas/de reunión y descomposición sin pérdida. Instantáneas históricas de CV enviado son inmutables; especificar eliminación/privacidad sin cambiar referencias históricas silenciosamente.
## Transacciones y concurrencia
Activar claves foráneas SQLite por conexión; evaluar WAL y reintentos acotados ante bloqueo. Una transacción para estado relacionado y auditoría; sin llamadas remotas en transacción de escritura. Unicidad de claves idempotencia de observaciones y reevaluar identidad candidata antes de confirmar. Versiones optimistas para conflictos. Instantes UTC más zona original cuando importa agenda. Migraciones versionadas, respaldo antes de migración destructiva, pruebas recuperación. PostgreSQL conserva semántica contractual, no necesariamente SQL idéntico.
## Sin conexión
Gestión de perfil, edición CV, candidaturas, preparación de entrevistas y notas funcionan sin red (RNF-01). Persistir antes de confirmar; búsqueda/IA de red fallan explícitamente sin perder cambios. Sincronización futura usa propiedad explícita, versiones y resolución de conflictos; fuera del MVP.

[English](../../02-sad/SAD-003-data-and-persistence.md)

Historial: 0.1.0 — 2026-12-16, PR #3 (integrado; estado actualizado en revisión de gobernanza, sin cambio de requisitos).
