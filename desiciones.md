# Registro de decisiones

## 2026-10-01 — Documentación arquitectónica del backend

- Se documentó la implementación real en `docs/arquitectura-backend.md` sin modificar arquitectura ni código de producción.
- La arquitectura se caracteriza como arquitectura en capas compatible con Clean Architecture y arquitectura hexagonal; no se afirma una adhesión formal a un único marco.
- Se documenta PostgreSQL como único almacenamiento y se deja explícita la ausencia de caché.
- Se diferencia validación/autorización JWT local de autenticación primaria: este backend valida *access tokens* RS256, pero no emite tokens ni implementa sesiones o rotación de *refresh tokens*.
- El flujo de renovación incluido en `archUml.txt` asigna esas responsabilidades al servicio externo `authService` y marca como no verificables sus detalles internos.
- El esquema consolidado `docs/database/schema.sql` se trata como fuente autoritativa. No se declara una estrategia de migraciones versionadas porque no existe un directorio `migrations/` ni ejecución automática en el arranque.
- El resumen de API se derivó de `src/interfaces/http/router.rs`, handlers y DTOs; los códigos se presentan como conjunto relevante por familia y no como una especificación OpenAPI generada.
- Los diagramas PlantUML separan adaptadores primarios, aplicación, dominio, infraestructura y dependencias externas.

## 2026-10-14 — Compatibilidad del endpoint de sesión activa

- `GET /activity-sessions/active` devuelve el detalle completo de la sesión activa en lugar del resumen.
- El handler reutiliza la consulta de detalle existente después de localizar la sesión activa; no se modifican el dominio, los contratos de repositorio ni el esquema PostgreSQL.
- La respuesta conserva `null` cuando no existe una sesión activa.
- El cambio mantiene compatibilidad con el APK anterior, que deserializa la respuesta como detalle, y con el APK corregido, que ignora campos adicionales del detalle.
