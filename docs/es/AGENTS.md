# Instrucciones para agentes de MCA

- Leer docs/README.md y los requisitos aprobados antes de programar.
- Trabajar solo en la rama solicitada. No aprobar ni fusionar en nombre del propietario.
- Preservar límites DDD, arquitectura limpia/hexagonal, SOLID y Clean Code.
- Cada especificación relevante de componente, propiedad o método debe incluir ruta exacta, tipo, visibilidad, entradas, salidas, invariantes, algoritmo, errores, logging, dependencias e identificadores de pruebas.
- Implementar primero las pruebas; usar BDD para comportamiento observable y pruebas de contrato/integración para persistencia y concurrencia.
- Usar errores tipados, códigos numéricos estables, logs estructurados sin datos sensibles e identificadores de correlación.
- Localizar textos de usuario en inglés, español y francés; detectar preferencias del sistema/navegador y usar inglés como respaldo.
- No inventar hechos profesionales ni confirmar identidad de ofertas sin evidencia. Conservar fuentes y relaciones entre agencias competidoras.
- Respetar permisos de proveedores, funcionamiento offline y privacidad. No publicar secretos ni registros reales de usuarios.
- Registrar cambios arquitectónicos como propuestas ADR. No tratar propuestas como aprobadas.
- Ejecutar controles aplicables y reportar resultados reales, incluidos fallos.

## Política de idiomas
El inglés es la versión oficial. Cada documento Markdown tiene una traducción al español en `docs/es/`, con las mismas rutas relativas, identificadores, versiones, estados de aprobación y contratos técnicos. Los documentos de raíz se reflejan directamente en `docs/es/`; el README principal se llama PROJECT-README.md para distinguirlo del índice. Actualizar ambos idiomas en el mismo PR. En caso de discrepancia prevalece el inglés. La internacionalización de la aplicación es independiente (EN/ES/FR).

[English](../../AGENTS.md)
