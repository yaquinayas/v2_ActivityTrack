# Arquitectura técnica del backend `v2ActivityTrackingService`

## Alcance y estado verificado

Este documento describe el código presente en el repositorio. El sistema es un microservicio HTTP escrito en Rust (edición 2024), basado en Axum 0.8, Tokio, SQLx 0.8 y PostgreSQL. Expone una API REST/JSON para administrar el contexto académico y registrar el esfuerzo docente mediante lotes de eventos generados por clientes *offline-first*.

No se identificaron Redis ni otra caché, WebSockets o gRPC. La autenticación primaria, la emisión de *access tokens*, la gestión de sesiones de identidad y la rotación de *refresh tokens* pertenecen a un servicio externo de identidad denominado por los *claims* como `authService`. Este backend únicamente valida *access tokens* JWT RS256 y aplica autorización basada en permisos.

## 1. Justificación arquitectónica y patrones de diseño

### 1.1 Arquitectura elegida

La solución implementa una arquitectura en capas con dependencias orientadas hacia el dominio, compatible con los principios de Clean Architecture y de arquitectura hexagonal:

1. `domain` contiene entidades, agregados, estados, eventos y reglas de negocio sin dependencias de Axum o SQLx.
2. `application` define casos de uso y puertos de repositorio. Sus contratos expresan necesidades del dominio sin conocer PostgreSQL.
3. `interfaces/http` adapta HTTP/JSON a comandos y consultas de aplicación.
4. `infrastructure` implementa puertos con PostgreSQL/SQLx y valida JWT mediante una clave pública RSA.
5. `presentation/middleware` contiene el extractor transversal de autenticación.
6. `main.rs` actúa como *composition root*: construye el pool, el validador y el estado compartido del router.

La arquitectura resulta adecuada porque el núcleo del problema no es CRUD puro: `ActivitySession` mantiene invariantes temporales y transiciones de estado, procesa eventos ordenados, reconstruye segmentos y calcula duración. Aislar estas reglas permite probarlas sin red ni base de datos y preserva su semántica frente a cambios de transporte o persistencia.

El flujo de escritura principal combina los patrones siguientes:

- **Aggregate**: `ActivitySession` es la frontera de consistencia para estado, segmentos y duración.
- **Domain Event / Event-driven input**: el cliente produce `ActivityEvent`; el agregado aplica cada evento. La tabla `activity_events` conserva el historial, aunque el sistema no es un *event store* puro porque también persiste el estado materializado de sesiones y segmentos.
- **Repository**: los rasgos de `application` desacoplan casos de uso y almacenamiento.
- **Dependency Injection**: `AppState` inyecta `Arc<PersistenceService>` y `Arc<dyn TokenValidator>`; el caso de uso recibe repositorios abstractos.
- **Unit of Work**: `PersistenceService::process_activity_events` comparte una transacción PostgreSQL entre repositorios y decide `commit` o `rollback`.
- **DTO/Mapper**: los DTO HTTP, los modelos SQLx y los modelos de dominio están separados mediante conversiones explícitas.
- **Strategy/Port**: `TokenValidator` permite sustituir el mecanismo concreto de validación sin introducir JWT en el dominio.

### 1.2 Requisitos no funcionales atendidos

| Atributo | Mecanismos implementados | Alcance y limitaciones |
|---|---|---|
| Escalabilidad | Ejecución asíncrona con Tokio/Axum, pool SQLx, servicio HTTP sin estado de sesión local e índices PostgreSQL. | El proceso puede replicarse si las instancias comparten PostgreSQL y la clave pública. La base de datos sigue siendo el punto central de coordinación; no hay caché, cola ni particionamiento. |
| Mantenibilidad | Separación de capas, repositorios como puertos, DTO y mapeadores explícitos, pruebas unitarias e integración. | `PersistenceService` concentra muchas operaciones de módulos distintos y funciona como fachada además de unidad de trabajo; aumenta su superficie de cambio. |
| Seguridad | JWT RS256, validación de firma, `exp`, `iat`, `sub`, audiencia e emisor; CORS configurable; permisos de docente y administrador; errores internos ocultos. | No hay emisión/revocación de tokens, rotación de *refresh tokens*, rate limiting, TLS o gestión de secretos dentro del servicio. Estas responsabilidades deben resolverse en infraestructura o en el servicio de identidad. |
| Desempeño | I/O no bloqueante, pool de conexiones, consultas filtradas/paginadas, índices y procesamiento por lote. | El procesamiento de eventos comprueba idempotencia evento por evento y las actualizaciones de sesión reemplazan sus segmentos; son decisiones simples y consistentes, pero implican más operaciones SQL. |
| Consistencia | Transacción única para sesión, segmentos y eventos; claves primarias, foráneas, restricciones e idempotencia por `event_id`. | La disponibilidad durante una partición depende de PostgreSQL; la tolerancia offline reside en el cliente y en el reenvío idempotente. |

### 1.3 Trade-offs

**Ventajas asumidas**

- Las reglas temporales pueden evolucionar y probarse independientemente de HTTP y PostgreSQL.
- Los lotes reducen acoplamiento temporal con clientes móviles y toleran conectividad intermitente.
- `event_id` y la restricción `(device_id, sequence_number)` permiten detectar reenvíos y conflictos de secuencia.
- El historial de eventos aporta trazabilidad útil para auditoría y para análisis académico del esfuerzo docente.
- JWT asimétrico permite validar identidad sin compartir la clave privada ni consultar al servicio de identidad en cada petición.

**Costes y riesgos aceptados**

- Existen más tipos, conversiones y archivos que en una aplicación CRUD de una sola capa.
- El estado materializado y el historial deben persistirse atómicamente para evitar divergencia.
- La transacción de un batch aumenta el tiempo de retención de conexión y bloqueos conforme crece el lote.
- La API confía en permisos incorporados al JWT hasta su expiración; una revocación externa no tiene efecto inmediato sin tokens cortos o introspección.
- El despliegue depende de aplicar previamente un esquema SQL consolidado; no existe aún un historial versionado de migraciones dentro de `migrations/`.

## 2. Dominio y estructura del código

### 2.1 Árbol anotado

```text
.
├── Cargo.toml                         # Dependencias y configuración del crate
├── Dockerfile                         # Build multietapa y runtime sin privilegios
├── docs/
│   └── database/
│       └── schema.sql                 # DDL PostgreSQL consolidado y autoritativo
└── src/
    ├── main.rs                        # Composition root y arranque HTTP
    ├── domain/                        # Núcleo sin Axum/SQLx
    │   ├── activity/                  # Agregado, segmentos, eventos, estados y errores
    │   ├── academic/                  # Periodos, cursos, grupos, contextos y catálogo
    │   ├── auth.rs                    # Usuario autenticado y evaluación de permisos
    │   ├── activity_suggestion.rs     # Sugerencias y su ciclo de revisión
    │   ├── onboarding.rs              # Estado de incorporación del docente
    │   └── teacher.rs                 # Docente sincronizado desde identidad
    ├── application/                   # Casos de uso y puertos
    │   ├── activity/                  # Procesamiento de batches y repositorios
    │   ├── academic/                  # Contratos de catálogos y contexto académico
    │   ├── auth.rs                    # TokenValidator y errores de autenticación
    │   └── *_repository.rs            # Puertos de sugerencias, onboarding y docentes
    ├── infrastructure/                # Adaptadores secundarios
    │   ├── auth/jwt.rs                # Adaptador JWT RS256
    │   └── persistence/postgres/       # Repositorios SQLx, filas, mappers y UoW
    ├── interfaces/http/               # Adaptadores primarios REST
    │   ├── router.rs                  # Rutas, CORS y AppState
    │   ├── *_handler.rs               # Controladores y autorización
    │   ├── *_dto.rs                   # Contratos JSON y parámetros de consulta
    │   └── http_error.rs              # Sobre de error uniforme
    └── presentation/middleware/
        └── auth.rs                    # Extractor Bearer y respuestas 401
```

### 2.2 Modelo de dominio y abstracciones

El agregado `ActivitySession` representa una sesión de trabajo de un docente dentro de un `TeachingContext`. Su estado es `Started`, `Paused`, `Completed` o `Cancelled`; contiene `ActivitySegment` y deriva `total_duration_seconds` de los intervalos registrados. `CaptureMode` distingue captura `LIVE` y `RETROSPECTIVE`.

`ActivityEvent` incluye `session_id`, metadatos (`id`, `device_id`, `sequence_number`, `occurred_at`) y un payload discriminado. Las variantes implementadas son `SessionStarted`, `SessionPaused`, `SessionResumed`, `SessionCompleted`, `SessionCancelled`, `ActivityStarted`, `ActivityEdited`, `ActivityDeleted` y `SessionEdited`.

El contexto académico relaciona docente, periodo y grupo. A su vez, grupo pertenece a curso; las definiciones de actividad se clasifican mediante modelo pedagógico, categoría y entrada de catálogo, y su disponibilidad se acota por periodo y grupo. Las sugerencias permiten que un docente proponga una actividad para revisión administrativa.

Los puertos principales incluyen repositorios de sesiones, consultas de sesiones, eventos, definiciones de actividad, catálogos académicos, sugerencias, onboarding y docentes. Las implementaciones `Sqlx*Repository` residen exclusivamente en infraestructura. Para el flujo de eventos, `ProcessActivityEventsUseCase` coordina ordenamiento, agrupación por sesión, idempotencia, carga o creación del agregado, aplicación y persistencia.

La inyección es manual y explícita. `main.rs` instancia dependencias concretas; `AppState` las comparte con handlers. No se utiliza contenedor de inversión de control ni macros de inyección.

## 3. Seguridad y mecanismos de comunicación

### 3.1 Protocolo

La comunicación expuesta es HTTP REST con cuerpos JSON. Axum realiza extracción tipada; JSON sintácticamente inválido o incompatible se rechaza antes del handler. CORS permite un origen configurable, los métodos `GET`, `POST`, `PUT`, `PATCH`, `DELETE` y los encabezados `Content-Type` y `Authorization`.

### 3.2 Autenticación y autorización implementadas

1. Un servicio de identidad externo autentica al usuario y emite un *access token* JWT firmado con RS256.
2. El cliente envía `Authorization: Bearer <token>`.
3. `AuthExtractor` obtiene el encabezado y delega en el puerto `TokenValidator`.
4. `JwtRs256Validator` verifica la firma con `JWT_PUBLIC_PEM_PATH`, exige `exp`, `iat` y `sub`, acepta audiencia `authClients`, emisor `authService` y una tolerancia temporal de 60 segundos.
5. `sub` debe ser un UUID. Los claims `email` y `perms` forman `AuthUser`.
6. El handler aplica autorización con los identificadores configurados en `TEACHER_PERMISSION_ID` y `ADMIN_PERMISSION_ID`.
7. La identidad autenticada se usa como `teacher_id` en recursos propios; no se confía en un identificador enviado por el cliente para el batch de actividad.

La ruta `/health` es pública. Las demás rutas registradas usan `AuthExtractor` y, por tanto, requieren Bearer token. Un token ausente, mal formado, inválido o expirado produce `401`; un usuario autenticado sin el permiso requerido produce `403`.

### 3.3 Gestión de sesión y refresh tokens

Este repositorio no crea una sesión de autenticación, no almacena *refresh tokens*, no expone login/logout/refresh y no implementa rotación. La gestión completa corresponde al `authService` externo. El flujo arquitectónico esperado, sin atribuirlo a este código, es:

1. El cliente autentica o presenta un *refresh token* al `authService`.
2. El `authService` valida vigencia, revocación y reutilización; rota el *refresh token* y devuelve un nuevo par de tokens.
3. El cliente descarta el *refresh token* anterior y usa el nuevo *access token* contra este backend.
4. Este backend valida localmente el nuevo *access token* con la clave pública.

No puede afirmarse, a partir de este repositorio, qué algoritmo de almacenamiento, familia de tokens, ventana de reutilización o mecanismo de revocación usa el servicio de identidad. Esos detalles deben documentarse desde el repositorio de `authService`.

### 3.4 Manejo de errores, transaccionalidad y middleware

- El formato común es `{"error":"mensaje"}`.
- Se usan `400` para validación de dominio o petición, `401` para autenticación, `403` para autorización, `404` para recursos/rutas inexistentes, `409` para conflictos de unicidad o estado, `422` para rechazo de extracción JSON de Axum y `500` para persistencia inesperada.
- Los errores SQL internos se transforman y no se exponen al cliente.
- El batch de actividad abre una transacción, construye repositorios que comparten esa transacción mediante `tokio::sync::Mutex`, ejecuta el caso de uso y hace `commit` únicamente si todas las validaciones y escrituras terminan. Ante error ejecuta `rollback`.
- La idempotencia se basa en `activity_events.id`; los eventos existentes se reportan en `ignored`.
- Antes de persistir, el servicio valida que la sesión y cada actividad correspondan al docente y al contexto académico autenticados.
- El middleware transversal implementado es autenticación mediante extractor. CORS se aplica como capa del router. No se observan rate limiting, compresión, trazas HTTP estructuradas, timeout global o correlation ID.

## 4. Especificación técnica de datos

### 4.1 Modelo conceptual nuclear

```text
Teacher 1 ── N TeachingContext N ── 1 AcademicPeriod N ── 1 AcademicPeriodType
                         │
                         └── N ── 1 Group N ── 1 Course

TeachingContext 1 ── N ActivitySession 1 ── N ActivitySegment N ── 1 ActivityDefinition
                                  │
                                  └── 1 ── N ActivityEvent

PedagogicalModel 1 ── N ActivityCategory
         │                       │
         └──────────── 1 ── N ActivityCatalogEntry N ── 1 ActivityDefinition

ActivityDefinition 1 ── N ActivityAvailability N ── 1 AcademicPeriod
                                      └──────── N ── 1 Group

Teacher 1 ── N ActivitySuggestion N ── 1 ActivityCategory
                         └──────── N ── 1 TeachingContext
Teacher 1 ── 1 TeacherOnboarding
```

Restricciones relevantes:

- `activity_events.id` es la clave de idempotencia; `(device_id, sequence_number)` también es único.
- Los segmentos y eventos pertenecen a una sesión y se eliminan en cascada con ella.
- Un contexto docente es único por `(teacher_id, academic_period_id, group_id)`.
- Una disponibilidad es única por `(activity_id, academic_period_id, group_id)`.
- Los rangos de periodo exigen `start_date <= end_date`.
- Las restricciones de estado limitan los valores persistibles para sugerencias, onboarding, captura y estados definidos en cada modelo.

### 4.2 Resumen de la API

Salvo `/health`, todos los endpoints requieren `Authorization: Bearer <JWT>`. En las familias administrativas, lectura admite docente o administrador cuando el handler lo establece y las mutaciones se reservan al administrador. Los endpoints propios usan el `sub` autenticado.

| Método y ruta | Contrato principal | Éxito | Errores relevantes |
|---|---|---|---|
| `GET /health` | Sin cuerpo | `200` | — |
| `POST /activity-events/batch` | `{events:[{event_id,session_id,device_id,sequence_number,occurred_at,event_type,...payload}]}`; respuesta `{accepted,ignored,rejected}` | `200` | `400`, `401`, `403`, `404`, `422`, `500` |
| `GET /activity-sessions` | Query: `teacher_id,state,academic_period_id,course_id,group_id,teaching_context_id,started_from,started_to,limit,offset`; lista de resúmenes | `200` | `400`, `401`, `403`, `500` |
| `GET /activity-sessions/active` | Sesión activa del docente autenticado | `200` | `401`, `403`, `404`, `500` |
| `GET /activity-sessions/{session_id}` | Detalle con contexto, segmentos e historial de eventos | `200` | `401`, `403`, `404`, `500` |
| `GET, POST /academic-period-types` | Filtros comunes / `{code,name}` | `200`, `201` | `400`, `401`, `403`, `409`, `500` |
| `GET, PUT, DELETE /academic-period-types/{id}` | Recurso / `{code,name}` | `200`, `204` | `400`, `401`, `403`, `404`, `409`, `500` |
| `PATCH /academic-period-types/{id}/status` | `{active}` | `200` | `400`, `401`, `403`, `404`, `500` |
| `GET, POST /academic-periods` | Filtros comunes / `{code,label,academic_period_type_id,start_date,end_date}` | `200`, `201` | `400`, `401`, `403`, `409`, `500` |
| `GET, PUT, DELETE /academic-periods/{id}` | Recurso / mismo contrato de escritura | `200`, `204` | `400`, `401`, `403`, `404`, `409`, `500` |
| `PATCH /academic-periods/{id}/status` | `{active}` | `200` | `400`, `401`, `403`, `404`, `500` |
| `GET, POST /courses` | Query `active,search,limit,offset` / `{code,name}` | `200`, `201` | `400`, `401`, `403`, `409`, `500` |
| `GET, PUT, DELETE /courses/{id}` | Recurso / `{code,name}` | `200`, `204` | `400`, `401`, `403`, `404`, `409`, `500` |
| `PATCH /courses/{id}/status` | `{active}` | `200` | `400`, `401`, `403`, `404`, `500` |
| `GET, POST /groups` | Query exige `course_id`; escritura `{course_id,code,name}` | `200`, `201` | `400`, `401`, `403`, `409`, `500` |
| `GET, PUT, DELETE /groups/{id}` | Recurso / `{code,name}` | `200`, `204` | `400`, `401`, `403`, `404`, `409`, `500` |
| `PATCH /groups/{id}/status` | `{active}` | `200` | `400`, `401`, `403`, `404`, `500` |
| `GET, POST /teaching-contexts` | Filtros por docente/periodo/curso/grupo/estado / `{teacher_id,academic_period_id,group_id}` | `200`, `201` | `400`, `401`, `403`, `409`, `500` |
| `GET, DELETE /teaching-contexts/{id}` | Recurso | `200`, `204` | `401`, `403`, `404`, `409`, `500` |
| `PATCH /teaching-contexts/{id}/status` | `{active}` | `200` | `400`, `401`, `403`, `404`, `500` |
| `GET /users/me/teaching-contexts` | Contextos vigentes del docente autenticado | `200` | `401`, `403`, `500` |
| `GET, POST /pedagogical-models` | Filtros comunes / `{code,name}` | `200`, `201` | `400`, `401`, `403`, `409`, `500` |
| `GET, PUT, DELETE /pedagogical-models/{id}` | Recurso / `{code,name}` | `200`, `204` | `400`, `401`, `403`, `404`, `409`, `500` |
| `PATCH /pedagogical-models/{id}/status` | `{active}` | `200` | `400`, `401`, `403`, `404`, `500` |
| `GET, POST /activity-categories` | Query exige `model_id`; escritura `{model_id,code,name,sort_order}` | `200`, `201` | `400`, `401`, `403`, `409`, `500` |
| `GET, PUT, DELETE /activity-categories/{id}` | Recurso / `{code,name,sort_order}` | `200`, `204` | `400`, `401`, `403`, `404`, `409`, `500` |
| `PATCH /activity-categories/{id}/status` | `{active}` | `200` | `400`, `401`, `403`, `404`, `500` |
| `GET, POST /activity-catalog-entries` | Filtros por actividad/modelo/categoría / `{activity_id,model_id,category_id}` | `200`, `201` | `400`, `401`, `403`, `409`, `500` |
| `GET, DELETE /activity-catalog-entries/{id}` | Entrada de catálogo enriquecida | `200`, `204` | `401`, `403`, `404`, `409`, `500` |
| `PATCH /activity-catalog-entries/{id}/status` | `{active}` | `200` | `400`, `401`, `403`, `404`, `500` |
| `GET, POST /activity-availabilities` | Filtros por actividad/periodo/curso/grupo / `{activity_id,academic_period_id,group_id}` | `200`, `201` | `400`, `401`, `403`, `409`, `500` |
| `GET, DELETE /activity-availabilities/{id}` | Disponibilidad | `200`, `204` | `401`, `403`, `404`, `409`, `500` |
| `PATCH /activity-availabilities/{id}/status` | `{active}` | `200` | `400`, `401`, `403`, `404`, `500` |
| `GET, POST /activity-definitions` | Filtros por contexto/categoría/estado; escritura `{code,name,description,category_id}` | `200`, `201` | `400`, `401`, `403`, `409`, `500` |
| `GET, PUT, DELETE /activity-definitions/{id}` | Recurso / `{code,name,description}` | `200`, `204` | `400`, `401`, `403`, `404`, `409`, `500` |
| `PATCH /activity-definitions/{id}/status` | `{active}` | `200` | `400`, `401`, `403`, `404`, `500` |
| `GET, PATCH /users/me/onboarding` | Recurso propio / `{status}` | `200` | `400`, `401`, `403`, `500` |
| `GET /teachers` | Lista de docentes sincronizados | `200` | `401`, `403`, `500` |
| `PUT /teachers/{teacher_id}` | `{email}`; alta o actualización idempotente | `200` | `400`, `401`, `403`, `409`, `500` |
| `GET, POST /activity-suggestions` | Filtros por estado/docente/fecha / `{category_id,teaching_context_id,proposed_name,proposed_description}` | `200`, `201` | `400`, `401`, `403`, `409`, `500` |
| `GET, PATCH, DELETE /activity-suggestions/{id}` | Recurso / `{proposed_name,proposed_description}` | `200`, `204` | `400`, `401`, `403`, `404`, `409`, `500` |
| `PATCH /activity-suggestions/{id}/review` | `{status,review_comment,code?,name?,description?}` | `200` | `400`, `401`, `403`, `404`, `409`, `500` |

Los filtros comunes de catálogo son `active`, `search`, `limit` y `offset`. Las fechas usan ISO 8601; los identificadores son UUID. El contrato fuente definitivo está en los DTO de `src/interfaces/http` y en `router.rs`.

## 5. Configuración y despliegue

### 5.1 Variables de entorno

| Variable | Obligatoria | Valor por defecto | Propósito |
|---|---:|---|---|
| `DATABASE_URL` | Sí | — | Cadena PostgreSQL de ejecución. |
| `JWT_PUBLIC_PEM_PATH` | No | `./keys/public.pem` | Clave pública RSA para validar JWT. El archivo debe existir y ser legible. |
| `TEACHER_PERMISSION_ID` | No | UUID definido en `main.rs` | Permiso de docente esperado en `perms`. |
| `ADMIN_PERMISSION_ID` | No | UUID definido en `main.rs` | Permiso administrativo esperado en `perms`. |
| `CORS_ALLOWED_ORIGIN` | No | `http://localhost:5173` | Único origen CORS permitido. |
| `PORT` | No | — | Si existe, escucha en `0.0.0.0:{PORT}` y prevalece sobre host/puerto separados. |
| `APP_HOST` | No | `0.0.0.0` | Host cuando `PORT` no está definido. |
| `APP_PORT` | No | `8080` | Puerto cuando `PORT` no está definido. |
| `RUST_LOG` | No | `info` en Docker | Nivel previsto de logging; el repositorio no instala actualmente un subscriber de tracing. |
| `TEST_DATABASE_URL` | Solo integración | — | Base PostgreSQL preparada para pruebas. |

`.env` se carga mediante `dotenvy` para desarrollo local y no debe versionarse.

### 5.2 Esquema y migraciones

El esquema autoritativo está consolidado en `docs/database/schema.sql`. Aunque SQLx se compila con la característica `migrate`, no existe un directorio `migrations/` ni una invocación automática de migraciones en el arranque. Por tanto, el procedimiento actual es aprovisionar PostgreSQL y aplicar el DDL antes de ejecutar el binario o las pruebas. La suite de integración requiere ejecución secuencial:

```bash
cargo test -- --test-threads=1
```

### 5.3 Contenedor y ejecución

El `Dockerfile` realiza una compilación multietapa con Rust 1.88 sobre Debian Bookworm, copia únicamente el binario al runtime, crea el usuario no privilegiado `appuser`, expone `8080` y ejecuta `activity-tracking-service`.

El despliegue debe proporcionar:

1. Una instancia PostgreSQL accesible con el esquema aplicado.
2. `DATABASE_URL` como secreto.
3. La clave pública RSA montada dentro del contenedor y `JWT_PUBLIC_PEM_PATH` apuntando a ella.
4. Los identificadores de permisos compatibles con `authService`.
5. La configuración CORS del frontend autorizado.
6. Terminación TLS, gestión de secretos y políticas de red en la plataforma, porque el binario sirve HTTP directamente.

No se encontraron `docker-compose.yml`, manifiestos Kubernetes, healthcheck de imagen ni automatización de migraciones. `/health` puede utilizarse como sonda HTTP de disponibilidad, pero solo confirma que el proceso atiende solicitudes; no verifica PostgreSQL ni el servicio de identidad.

## Consideraciones para uso académico

La contribución arquitectónica central es la combinación de captura *offline-first*, procesamiento idempotente por lotes, agregado temporal y persistencia atómica de estado e historial. Para un artículo técnico debe distinguirse entre: (a) eventos como protocolo de sincronización; (b) historial persistido para trazabilidad; y (c) estado materializado para consulta operacional. La evaluación empírica debería medir al menos tasa de reenvíos, tamaño de lote, latencia transaccional, conflictos por secuencia, tiempo de recuperación tras desconexión y consistencia entre sesión, segmentos e historial.
