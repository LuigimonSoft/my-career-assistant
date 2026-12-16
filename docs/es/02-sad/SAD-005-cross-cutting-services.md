# SAD-005 — Servicios transversales

Versión: 0.1.0 | Estado: línea base integrada — PR #3

## Errores y localización
Proponer códigos numéricos estables de seis dígitos TMMSSS: T categoría, MM módulo registrado, SSS secuencia. Categorías: 1 dominio, 2 advertencia, 3 información, 4 éxito, 5 infraestructura, 6 seguridad, 7 validación. Registro evita reutilización y distingue IDs de módulos de capacidades PRD. Errores internos tipados se mapean a DTO seguro (código, clave mensaje, argumentos seguros, ID correlación); sin mensajes SQL/proveedor crudos. Localizar EN/ES/FR mediante preferencia explícita admitida, luego preferencias ordenadas sistema/navegador, idioma exacto/base y respaldo inglés. Formato regional separado del idioma de mensaje.
## Diagnóstico y auditoría
Tracing estructurado nativo, IDs correlación entre IPC/caso de uso/proveedor, niveles y rotación local acotada. No registrar texto CV, notas, teléfono/correo, tokens ni cuerpos crudos de proveedor. Auditar cambios relevantes por separado, transaccionalmente cuando cambia estado; registrar IDs/acción/fecha, minimizar datos personales. Telemetría desactivada por defecto; reporte remoto requiere consentimiento separado.
## Seguridad y privacidad
Fronteras de amenazas: webview/IPC no confiable, archivos importados y texto proveedor, filesystem local, IA opcional. Validar tamaños, esquemas y rutas; restringir permisos Tauri y CSP; sanear texto externo renderizado; usar almacén credenciales SO; TLS remoto. IA opcional requiere consentimiento informado antes de enviar datos mínimos del candidato, trata texto externo como datos no instrucciones, devuelve sugerencias editables solamente. Sin envíos silenciosos. Cifrado BD local y retención respaldos siguen abiertos; no afirmar almacenamiento cifrado.
## Accesibilidad
Acceso teclado, foco visible, etiquetas accesibles e indicadores de estado no basados solo en color para flujos esenciales. Validar en plataformas escritorio admitidas.

[English](../../02-sad/SAD-005-cross-cutting-services.md)

Historial: 0.1.0 — 2026-12-16, PR #3 integrado; estado actualizado, sin cambio de requisitos.
