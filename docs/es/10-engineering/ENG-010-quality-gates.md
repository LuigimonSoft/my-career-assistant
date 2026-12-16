# ENG-010 — Controles de calidad

Estado: línea base integrada; revisión documental pendiente. Adopción de SonarQube solicitada por el propietario; umbrales propuestos.

## Política
MCA permanece público para facilitar el análisis gratuito. Evaluar elegibilidad SonarQube Cloud Free/OSS y disponibilidad del analizador Rust en el plan elegido. La licencia propietaria provisional se aplica; la visibilidad pública no establece licencia de código abierto. Configurar proyecto y credenciales fuera de Git. No publicar tokens.

## Controles propuestos
- rustfmt y Clippy aprobados (advertencias prohibidas en código propio, excepciones documentadas).
- Pruebas unitarias, BDD, integración y contrato aprobadas.
- Cobertura de código nuevo >= 80%; objetivo dominio 95%, aplicación 90% (propuestos, medición separada).
- Duplicación de código nuevo <= 3% cuando sea compatible.
- Ningún problema nuevo bloqueante/crítico; revisar hotspots de seguridad; calificaciones A en fiabilidad, seguridad y mantenibilidad de código nuevo cuando sea compatible.
- Cargo Audit/Deny aprobados o con excepciones documentadas y aprobadas.
- Contratos SQLite/PostgreSQL aprobados cuando existan adaptadores.
- Identificadores de mensajes únicos; catálogos EN/ES/FR completos; logs sin datos sensibles.
- Aprobación del propietario y controles requeridos exitosos antes de fusionar.

## Integración CI
Usar GitHub Actions con dependencias fijadas y revisadas. Generar cobertura Rust mediante cargo-llvm-cov; verificar formato de cobertura Rust admitido por SonarQube y funciones del analizador con una prueba de concepto mínima. Aplicar mínimo privilegio y secretos seguros; PR de forks no confiables no deben recibir secretos. Configurar controles de estado obligatorios solo tras una línea base exitosa. No afirmar que el análisis está configurado hasta que el primer escaneo sea exitoso.

## Referencias
- https://www.sonarsource.com/open-source-editions/
- https://docs.sonarsource.com/sonarqube-cloud/administering-sonarcloud/managing-subscription/subscription-plans

## Estado
Todavía no hay código de aplicación, flujo CI, clave de proyecto SonarQube ni resultados de escaneo.

[English](../../10-engineering/ENG-010-quality-gates.md)

Historial: 0.1.0 — 2026-12-16, PR #1 (integrado); 0.2.0 — 2026-12-16, revisión de gobernanza pendiente de aprobación. Licencia: propietaria provisional.
