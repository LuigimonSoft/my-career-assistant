# ADR-009 — Adaptadores de persistencia temporales

Estado: Aceptado como dirección de desarrollo por el propietario; registro en revisión. Fecha: 2026-12-16.

## Contexto
SQLite aún no está disponible en la versión revisada de rquery-orm; otro equipo trabaja en [Issue #6](https://github.com/LuigimonSoft/rquery-orm/issues/6).

## Opciones
Esperar al ORM; acoplar MCA directamente a rusqlite; o mantener puertos de aplicación con adaptadores intercambiables.

## Decisión
Continuar con puertos de aplicación, adaptador en memoria para pruebas y SQLite de referencia temporal. No sustituir la elección definitiva del ORM ni declarar el adaptador temporal listo para producción. No exponer tipos de drivers en dominio o aplicación.

## Consecuencias
Desarrollo paralelo y pruebas independientes del driver; coste de mantener adaptadores y contratos. El esquema de experimentación no es el DBD definitivo.

## Confirmación y salida
Definir DBD, diseño técnico y pruebas antes del corte vertical. Ejecutar contratos comunes en memoria y SQLite según capacidades; persistencia real y migraciones requieren motor real. Integrar versión revisada del ORM solo tras comprobar contratos, datos existentes, migración/rollback y paridad PostgreSQL aplicable. Retirar adaptador temporal tras aceptación explícita. No hay implementación de estos puertos todavía.

Referencias: ADR-003, ADR-004, ENG-012.

[English](../../adr/ADR-009-temporary-persistence-adapters.md)
