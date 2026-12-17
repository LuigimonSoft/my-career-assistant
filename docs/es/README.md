# Documentación de MCA

Estado por entrega; los cambios requieren aprobación del propietario antes de integrarse.

## Estado documental
| Documento | Estado |
|---|---|
| [MVP](00-mvp/MVP-001-scope.md) | Integrado |
| [PRD](01-prd/PRD-000-product-requirements.md) | Integrado |
| [SAD](02-sad/SAD-000-software-architecture.md) | Integrado |
| [BSD](03-behavior/BSD-000-behavior-specification.md) | Integrado |
| DBD, TDD-SPEC, TSD, ICD, RTM, IMP | Planeados |
| [PoC SQLite](10-engineering/ENG-012-sqlite-poc.md) | En revisión |
| Adaptadores temporales y corte vertical | Planeados |
| [Gobernanza](10-engineering/ENG-011-documentation-governance.md) | Integrado |

[Glosario](GLOSSARY.md) · [ADR](adr/README.md) · [Historial](CHANGELOG.md)

## Ingeniería
- [Controles de calidad y SonarQube](10-engineering/ENG-010-quality-gates.md)
- [Contribuciones](CONTRIBUTING.md)
- [Instrucciones para agentes](AGENTS.md)

Toda la documentación es Markdown.

## Política de idiomas
El inglés es la versión oficial. Cada documento Markdown tiene una traducción al español en `docs/es/`, con las mismas rutas relativas, identificadores, versiones, estados de aprobación y contratos técnicos. Revisar equivalencia semántica y cada obligación, no solo IDs. Los documentos de raíz se reflejan directamente en `docs/es/`; el README principal se llama PROJECT-README.md para distinguirlo del índice. Actualizar ambos idiomas en el mismo PR. En caso de discrepancia prevalece el inglés. La internacionalización de la aplicación es independiente (EN/ES/FR).

[English](../README.md)
