# SAD-006 — Ejecución y calidad

Versión: 0.1.0 | Estado: línea base integrada — PR #3

## Ejecución y entrega
Runtime nativo Tokio posee llamadas asíncronas proveedor y planificación; concurrencia acotada, timeouts, cancelación y backoff con jitter; aislar E/S bloqueante archivos/BD en workers apropiados. Comandos Tauri devuelven resultados tipados. Recordatorios locales de mejor esfuerzo sujetos a permisos SO y estado de ejecución; informar fallos detectables; no prometer entrega con aplicación cerrada hasta validar adaptador.
## Presupuestos medibles propuestos
Fixture referencia: 10.000 publicaciones, 1.000 candidaturas, 100 versiones CV; hardware referencia propuesto 4 núcleos, 8 GB RAM, SSD. Lista/consulta local caliente p95 <= 300 ms, confirmación edición local p95 <= 500 ms, arranque frío <= 3 s; medir build release, 100 operaciones locales después de 10 calentamientos y 10 arranques fríos (informar máximo arranque frío). Timeout proveedor 30 s, máximo 4 peticiones concurrentes por proveedor sujeto a límites más estrictos; cancelación detiene nuevas peticiones en 1 s, escrituras confirmadas siguen válidas. Todos son objetivos propuestos, no mediciones; revisar tras prototipo y aprobación.
## Calidad y arquitectura de pruebas
Pruebas unitarias dominio sin BD; aplicación usa fakes y reloj/generador ID inyectados; suites contrato repositorio SQLite y PostgreSQL cuando existan; integración prueba migraciones/rollback/concurrencia; BDD cubre comportamiento producto; UI/IPC valida contratos, teclado y localización errores. SonarQube Cloud, rustfmt, Clippy, cobertura y auditoría dependencias según ENG-010. Sin pruebas runtime ni escaneo realizados.
## Despliegue
Paquetes escritorio y firma/notarización requieren prueba plataforma. Validar primero macOS propuesto; Windows/Linux siguen objetivos. Matriz GitHub Actions prevista; secretos nunca en repositorio. Web/multiusuario, móvil y sync diferidos.

[English](../../02-sad/SAD-006-runtime-and-quality.md)

Historial: 0.1.0 — 2026-12-16, PR #3 integrado; estado actualizado, sin cambio de requisitos.
