# Contribuir a MCA

Trabajar en ramas de revisión. Nunca fusionar en main sin aprobación expresa del propietario. Los PR en borrador contienen especificaciones sin aprobar. Cada cambio debe referenciar los identificadores de requisitos, comportamientos, métodos y pruebas aplicables.

Aplicar desarrollo dirigido por especificaciones, DDD, SOLID, Clean Code, TDD (rojo/verde/refactorización) y BDD (Gherkin). Definir contratos antes de implementar. Mantener equivalencia entre SQLite y PostgreSQL; justificar 5FN mediante claves candidatas y dependencias.

Controles: rustfmt, Clippy, pruebas unitarias, de contrato, integración y BDD, cobertura, auditoría de dependencias y SonarQube Cloud cuando esté configurado. Ver [ENG-010](10-engineering/ENG-010-quality-gates.md).

Repositorio público: usar datos sintéticos; nunca publicar datos personales, CV reales, credenciales, tokens ni logs de diagnóstico. Licencia pendiente; la visibilidad pública no equivale a una licencia de código abierto.

## Política de idiomas
El inglés es la versión oficial. Cada documento Markdown tiene una traducción al español en `docs/es/`, con las mismas rutas relativas, identificadores, versiones, estados de aprobación y contratos técnicos. Los documentos de raíz se reflejan directamente en `docs/es/`; el README principal se llama PROJECT-README.md para distinguirlo del índice. Actualizar ambos idiomas en el mismo PR. En caso de discrepancia prevalece el inglés. La internacionalización de la aplicación es independiente (EN/ES/FR).

[English](../../CONTRIBUTING.md)
