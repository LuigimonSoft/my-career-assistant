# ENG-012 — Prueba de concepto SQLite

Versión: 0.2.0 | Estado: revisión — repetición de pruebas pendiente

## Hallazgo
El código revisado de rquery-orm (rama master, src/db.rs y Cargo.toml) solo expone SQL Server y PostgreSQL. SQLite no está soportado. La conexión PostgreSQL acepta certificados/nombres inválidos y contempla conexión sin TLS; corregir antes de producción remota.

## Experimento de control
Se usa rusqlite con SQLite incluido y Tokio spawn_blocking exclusivamente en experiments/sqlite-persistence. No es una implementación de rquery-orm ni un adaptador aprobado para producción. No se modifica el repositorio ORM. El esquema mínimo sintético no es el DBD definitivo ni una demostración 5FN.

## Verificación
RF-01-001, RNF-01, RNF-02, RNF-03, RNF-08, ADR-004.
- Migración repetible y lectura tras cerrar/reabrir conexiones.
- Parámetros, unicidad, claves foráneas, rollback y validación de nombre y habilidades (incluidos espacios Unicode). El rollback se prueba con fallo real de BD independiente de la validación.
- Dos escrituras concurrentes mediante Tokio.
- Ejecutar cargo test --workspace en Linux, macOS y Windows. La ejecución inicial de CI pasó en los tres sistemas; repetir tras corregir validación de habilidades en blanco. no se verifica reinicio de proceso completo, paridad PostgreSQL, integración UI ni ORM.
- Probar posteriormente dialecto SQLite, marcadores de parámetros, conversión de tipos, mapeo de filas, CRUD, migraciones y transacciones en rquery-orm; reutilizar pruebas de contrato. Revisar licencia y dependencias antes de adopción.

## Estrategia temporal acordada
Mientras el equipo ORM implementa [rquery-orm Issue #6](https://github.com/LuigimonSoft/rquery-orm/issues/6), MCA continúa con puertos de persistencia propios en la capa de aplicación, adaptador en memoria para pruebas y adaptador SQLite de referencia mediante rusqlite. Este experimento todavía no implementa los puertos definitivos. No inventar API futura del ORM ni introducir tipos de driver en dominio o casos de uso. El DBD y las especificaciones técnicas del primer corte vertical preceden a su implementación. Los adaptadores deben ejecutar contratos compartidos; pruebas de persistencia y migración reales no se sustituyen por memoria. Integración definitiva requiere versión revisada del ORM, compatibilidad de datos, pruebas de migración, rollback y paridad contractual. Adaptador de referencia no aprobado para producción. Ver [ADR-009](../adr/ADR-009-temporary-persistence-adapters.md).

[English](../../10-engineering/ENG-012-sqlite-poc.md)
