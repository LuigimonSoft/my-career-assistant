# MVP-001 — Alcance del producto

Versión: 0.2.0 | Estado: línea base integrada — PR #1; revisión documental pendiente

## Objetivo
Permitir que un candidato complete localmente un ciclo real de búsqueda de empleo, desde el perfil profesional hasta el descubrimiento de oportunidades, seguimiento de candidaturas, preparación de entrevistas y retroalimentación.

## Alcance
| ID | Capacidad | Aceptación mínima |
|---|---|---|
| MVP-F01 | Perfil profesional | Registrar y editar experiencia, educación, habilidades e idiomas. |
| MVP-F02 | CV y ATS | Crear, adaptar, versionar y exportar CV; conservar hechos y explicar estimaciones ATS. |
| MVP-F03 | JDE | Buscar en un proveedor autorizado e importar manualmente; soportar fallos parciales del proveedor. |
| MVP-F04 | JISI | Conservar publicaciones por fuente, identificar vacantes probablemente iguales, revisar coincidencias ambiguas, inferir fuente original con evidencia y distinguir empleador de agencias competidoras. |
| MVP-F05 | Compatibilidad | Explicar ajuste del perfil y carencias de requisitos obligatorios. |
| MVP-F06 | Empresas y contactos | Registrar organizaciones, reclutadores y canales de contacto. |
| MVP-F07 | Candidaturas | Registrar estado, etapas configurables, historial y versión de CV enviada. |
| MVP-F08 | Entrevistas y calendario | Agendar, reprogramar y registrar entrevistas y recordatorios locales. |
| MVP-F09 | Preparación | Preparar discursos, preguntas técnicas/conductuales y notas; proveedor IA opcional con consentimiento y alternativa manual. |
| MVP-F10 | Seguimiento | Registrar comunicaciones manuales, notas, retroalimentación y métricas básicas. |
| MVP-F11 | Fundamentos | Errores numerados, logs estructurados sin datos sensibles, auditoría, localización EN/ES/FR, detección automática y respaldo inglés. |

## JDE y JISI
JDE (Job Discovery Engine) y JISI (Job Identity & Source Intelligence): ver [glosario](../GLOSSARY.md).
JDE recupera y normaliza fuentes autorizadas; JISI resuelve identidad canónica, conserva hechos específicos de fuentes y evidencia, registra incertidumbre y permite correcciones. Comparar vías directas y agencias usando condiciones, compensación y evidencia conocidas; lo desconocido permanece desconocido. No se presupone acceso automatizado a LinkedIn/Indeed. Reprocesar no debe crear duplicados.

## Plataforma y restricciones
Prioridad escritorio Tauri + Leptos/WASM, dominio/aplicación Rust compartidos, runtime asíncrono nativo Tokio, persistencia local SQLite y diseño lógico 5FN. Evaluar soporte SQLite de rquery-orm y paridad PostgreSQL. Se propone validar primero macOS; Windows/Linux siguen siendo objetivos. Los flujos locales esenciales deben funcionar sin red; descubrimiento e IA remota pueden requerirla.

## Exclusiones
Se difieren despliegue multiusuario en nube, sincronización entre dispositivos, lanzamiento móvil, reconocimiento automático de llamadas, negociación avanzada, envío automático de candidaturas y análisis avanzado de agencias. La arquitectura no debe impedirlos.

## Aceptación
Un candidato sintético puede crear perfil y CV, importar publicaciones duplicadas de dos fuentes sin duplicar vacantes canónicas, conservar evidencia de agencias/fuentes, adaptar un CV sin inventar hechos, registrar candidatura, agendar entrevista, preparar notas y registrar retroalimentación. Las operaciones locales esenciales sobreviven al reinicio y funcionan offline. El código de error permanece estable en EN/ES/FR. Los logs no contienen secretos ni datos privados. Pasan las pruebas unitarias, BDD, de contrato e integración aplicables y controles de calidad.

## Decisiones abiertas
Confirmar secuencia de plataformas; seleccionar primer proveedor autorizado, formato de exportación CV, proveedor IA, umbrales detallados de aceptación y estrategia de compatibilidad de persistencia. Este documento no afirma implementación ni ejecución de pruebas.

[English](../../00-mvp/MVP-001-scope.md)

Historial: 0.1.0 — 2026-12-16, PR #1 (integrado); 0.2.0 — 2026-12-16, revisión de gobernanza pendiente de aprobación. Licencia: propietaria provisional.
