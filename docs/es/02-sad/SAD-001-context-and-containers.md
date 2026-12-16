# SAD-001 — Contexto y contenedores

Versión: 0.1.0 | Estado: línea base integrada — PR #3

## Contexto del sistema
El candidato controla registros locales. Proveedores autorizados devuelven ofertas; proveedor IA opcional recibe solo datos mínimos aprobados. Reclutadores y empleadores son entidades registradas, no usuarios del MVP.
```mermaid
flowchart LR
 U[Candidato] --> UI[Leptos WASM]
 UI -->|Tauri IPC| N[Aplicación nativa Rust]
 N --> DB[(SQLite)]
 N --> J[Proveedores autorizados]
 N --> A[Proveedor IA opcional]
 N --> K[Almacén de credenciales SO]
```
## Contenedores y límites de confianza
Webview es entrada no confiable; comandos IPC tipados y permitidos validan todas las solicitudes. Proceso nativo posee persistencia, acceso a credenciales, exportación y red. SQLite reside en directorio de datos de aplicación del SO; secretos en almacén de credenciales del SO. Proveedores externos son fuentes no confiables. MVP no necesita listener de red entrante.
## Topología futura
Cliente web usa API HTTPS en lugar de IPC; adaptador servidor Rust propuesto invoca mismos contratos de aplicación y adaptador PostgreSQL con contexto explícito de tenant. Tauri móvil requiere validación de plataforma. No exponer archivos SQLite ni compartir BD de escritorio por red.

[English](../../02-sad/SAD-001-context-and-containers.md)

Historial: 0.1.0 — 2026-12-16, PR #3 (integrado; estado actualizado en revisión de gobernanza, sin cambio de requisitos).
