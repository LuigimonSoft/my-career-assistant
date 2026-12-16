# PRD-002 — Requisitos no funcionales

Versión: 0.1.0 | Estado: línea base integrada — PR #2

Los umbrales no acordados se definirán en SAD; ENG-010 establece controles propuestos, no resultados.

| ID | Área | Requisito | Verificación prevista |
|---|---|---|---|
| RNF-01 | Sin conexión | Los flujos locales esenciales de gestión del perfil, edición de CV, candidaturas, preparación de entrevistas y notas deben funcionar sin conexión a la red; las funciones que requieren conexión deben fallar de forma explícita sin perder los cambios locales. | Desconectar red, editar y reiniciar; comparar registros; intentar búsqueda. |
| RNF-02 | Persistencia | Usar SQLite local; diseñar relaciones en 5FN y evaluar soporte rquery-orm y paridad PostgreSQL antes de fijar adaptadores. | Revisar claves candidatas y dependencias de reunión; ejecutar contratos al implementar. |
| RNF-03 | Integridad | Escrituras atómicas para cambios relacionados y auditoría; rechazar referencias inválidas; fallos no dejan estado parcial confirmado. | Inyectar fallo de persistencia y verificar rollback e integridad referencial. |
| RNF-04 | Privacidad | Minimizar datos personales; informar transferencias externas y obtener consentimiento antes de enviar datos a IA opcional; no publicar fixtures reales. | Inspeccionar peticiones con consentimiento denegado y concedido; revisar fixtures. |
| RNF-05 | Seguridad | Proteger credenciales con almacenamiento seguro de plataforma; validar entradas no confiables; mínimo privilegio y transporte seguro. | Revisar amenazas y pruebas negativas de entradas y secretos. |
| RNF-06 | Observabilidad | Logs estructurados con IDs de correlación y códigos estables; ocultar datos personales y tokens; separar auditoría de diagnóstico. | Provocar errores conocidos e inspeccionar logs y eventos. |
| RNF-07 | Localización | Mensajes de aplicación EN/ES/FR con respaldo inglés; códigos independientes del idioma; formatos regionales de fecha y números. | Probar idiomas admitidos, regionales y no admitidos e integridad de catálogos. |
| RNF-08 | Arquitectura | Usar Rust, Tauri, Leptos/WASM y Tokio asíncrono nativo; mantener dominio independiente de UI y persistencia; evitar bloquear UI. | Revisar grafo de dependencias y probar cancelación/respuesta; definir presupuestos en SAD. |
| RNF-09 | Calidad | Aplicar controles ENG-010, DDD, SOLID, Clean Code, TDD y BDD; trazar cada requisito a verificación. | Inspeccionar resultados CI y matriz de trazabilidad cuando existan. |
| RNF-10 | Accesibilidad | Flujos esenciales con navegación por teclado, foco visible y etiquetas accesibles; no depender solo del color. | Pruebas manuales con teclado y tecnología asistiva en escritorio admitido. |
| RNF-11 | Portabilidad | Objetivos escritorio macOS, Windows y Linux; validar macOS primero sigue propuesto; no impedir móvil/web ni sincronización futura. | Revisar dominio independiente de plataforma y matriz de compilación/pruebas. |
| RNF-12 | Cumplimiento de proveedores | Solo adquisición autorizada; respetar cuotas y términos; no presuponer acceso LinkedIn/Indeed. | Revisar autorización y pruebas de límites/errores por proveedor. |

[English](../../01-prd/PRD-002-non-functional-requirements.md)

Historial: 0.1.0 — 2026-12-16, PR #2 (integrado; estado actualizado en revisión de gobernanza, sin cambio de requisitos).
