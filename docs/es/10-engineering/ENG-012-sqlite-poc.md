# ENG-012 — Prueba de concepto SQLite

Versión: 0.1.0 | Estado: propuesta — ejecución pendiente

## Hallazgo
El código revisado de rquery-orm (rama master, src/db.rs y Cargo.toml) solo expone SQL Server y PostgreSQL. SQLite no está soportado. La conexión PostgreSQL acepta certificados/nombres inválidos y contempla conexión sin TLS; corregir antes de producción remota.

## Experimento de control
Se usa rusqlite con SQLite incluido y Tokio spawn_blocking exclusivamente en experiments/sqlite-persistence. No es una implementación de rquery-orm ni un adaptador aprobado para producción. No se modifica el repositorio ORM. El esquema mínimo sintético no es el DBD definitivo ni una demostración 5FN.

## Verificación
RF-01-001, RNF-01, RNF-02, RNF-03, RNF-08, ADR-004.
- Migración repetible y lectura tras cerrar/reabrir conexiones.
- Parámetros, unicidad, claves foráneas, rollback y validación de nombre.
- Dos escrituras concurrentes mediante Tokio.
- Ejecutar cargo test --workspace en Linux, macOS y Windows. Resultados pendientes; no se verifica reinicio de proceso completo, paridad PostgreSQL, integración UI ni ORM.
- Probar posteriormente dialecto SQLite, marcadores de parámetros, conversión de tipos, mapeo de filas, CRUD, migraciones y transacciones en rquery-orm; reutilizar pruebas de contrato. Revisar licencia y dependencias antes de adopción.

[English](../../10-engineering/ENG-012-sqlite-poc.md)
