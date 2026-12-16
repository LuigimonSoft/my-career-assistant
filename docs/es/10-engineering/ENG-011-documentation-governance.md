# ENG-011 — Gobernanza documental

Versión: 0.1.0 | Estado: propuesta — revisión requerida

Política de idiomas: [índice](../README.md#política-de-idiomas).

- Cada obligación de requisito debe tener comportamiento y verificación observables; no usar marcadores genéricos Gherkin.
- Revisar equivalencia semántica EN/ES, IDs, referencias, enlaces, versiones y estados.
- Registrar cambios y PR de aprobación en [historial](../CHANGELOG.md). Incrementar versión ante cambios semánticos; versiones independientes del producto. ADR propuestos no se aceptan automáticamente al fusionar.
- Registrar ADR individuales con formato MADR; conservar decisiones sustituidas.
- Próxima validación técnica: PoC rquery-orm/SQLite para conexiones, tipos, FK, migraciones, transacciones, rollback, concurrencia y Tokio; después corte vertical perfil → guardar → reiniciar → leer, con especificación y pruebas mínimas antes del código. Ajustar documentos con evidencia.
- Plan de CI: validador Rust de enlaces, traducciones, IDs, referencias, versiones, estados y sintaxis Gherkin; revisión humana de semántica y cobertura. No implementado todavía.

[English](../../10-engineering/ENG-011-documentation-governance.md)
