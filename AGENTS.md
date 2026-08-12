CONTEXTO DEL PROYECTO — v2ActivityTrackingService
=================================================
## Database

The consolidated PostgreSQL schema used by this service is documented at:

`docs/database/schema.sql`

Estoy desarrollando en Rust un microservicio llamado:

v2ActivityTrackingService

El objetivo es registrar el tiempo dedicado por docentes a actividades académicas.

IMPORTANTE:
Este proyecto forma parte de una tesis de maestría sobre estimación del esfuerzo docente en contextos universitarios no presenciales.

La arquitectura y lógica de dominio ya han sido trabajadas extensamente.
NO quiero rediseñar el proyecto ni introducir mejoras arquitectónicas no solicitadas.
Quiero continuar la implementación existente paso a paso.


=================================================
1. OBJETIVO FUNCIONAL
=================================================

El servicio registra sesiones de actividad mediante EVENTOS.

El cliente es offline-first.

NO existen endpoints independientes tipo:

POST /start
POST /pause
POST /resume
POST /complete

En su lugar, los clientes generan eventos localmente y posteriormente envían lotes:

POST /activity-events/batch

Ejemplo conceptual:

SessionStarted
ActivityStarted
SessionPaused
SessionResumed
SessionCompleted

Los eventos pueden llegar juntos en un mismo batch.

Un batch también puede contener eventos pertenecientes a varias sesiones.


=================================================
2. DECISIONES IMPORTANTES YA TOMADAS
=================================================

Estas decisiones NO deben modificarse salvo que encontremos un error concreto.

- Arquitectura por capas.
- Domain no conoce SQLx.
- Application define los contratos de repositorio.
- Infrastructure implementa esos contratos con PostgreSQL/SQLx.
- Procesamiento basado en eventos.
- Offline-first.
- Los eventos llegan en batches.
- Los eventos se ordenan antes de procesarlos.
- Los eventos se agrupan por session_id.
- Un batch puede contener varias sesiones.
- event_id proporciona idempotencia.
- Si un evento ya existe, se ignora.
- El dominio procesa los eventos mediante ActivitySession::apply(...).
- La creación de ActivitySession es implícita al recibir SessionStarted.
- No existe endpoint separado para crear una sesión.
- Los segmentos pertenecen al agregado ActivitySession.
- total_duration_seconds se deriva de los segmentos.
- Los eventos históricos se almacenan en activity_events.
- PostgreSQL es actualmente la implementación concreta.
- SQLx está en Infrastructure, no en Domain/Application.


=================================================
3. SEMÁNTICA TRANSACCIONAL ACORDADA
=================================================

Conceptualmente queremos:

cliente
   |
   v
POST /activity-events/batch
   |
   v
ProcessActivityEventsUseCase
   |
   +--> ordenar eventos
   |
   +--> agrupar por session_id
   |
   +--> comprobar idempotencia
   |
   +--> cargar/crear ActivitySession
   |
   +--> session.apply(event)
   |
   +--> persistir sesión
   +--> persistir segmentos
   +--> persistir eventos
   |
   v
PostgreSQL

La intención final es que la persistencia del batch sea transaccional.

Ya empezamos a trabajar UnitOfWork/persistencia SQLx, pero estamos terminando primero los repositorios concretos.


=================================================
4. CASOS DE USO DEL DOMINIO
=================================================

Se contemplan estos escenarios:

1. Sesión en vivo sin actividad inicialmente clasificada.

SessionStarted
→ SessionCompleted
→ posteriormente ActivityEdited para clasificar/segmentar.

2. Sesión en vivo con actividad.

SessionStarted
→ ActivityStarted
→ SessionCompleted.

3. Segmentación posterior.

SessionStarted
→ SessionCompleted
→ ActivityEdited con segmentos.

4. Sesión manual.

SessionEdited
→ ActivityEdited.

5. Recuperación de sesiones abandonadas.

También existe lógica para pausa/reanudación.


=================================================
5. EVENTOS DEL DOMINIO
=================================================

Archivo:

src/domain/activity/activity_event.rs

Estructura actual:

pub struct ActivityEvent {
    pub session_id: Uuid,
    pub metadata: ActivityEventMetadata,
    pub payload: ActivityEventPayload,
}

Metadata:

pub struct ActivityEventMetadata {
    pub id: Uuid,
    pub device_id: String,
    pub sequence_number: i64,
    pub occurred_at: DateTime<Utc>,
}

Payload actual:

pub enum ActivityEventPayload {
    SessionStarted,

    SessionPaused,

    SessionResumed {
        segment_id: Uuid,
        activity_definition_id: Option<Uuid>,
    },

    SessionCompleted,

    ActivityStarted {
        segment_id: Uuid,
        activity_definition_id: Uuid,
    },

    ActivityEdited {
        segment_id: Uuid,
        activity_definition_id: Uuid,
        started_at: DateTime<Utc>,
        ended_at: DateTime<Utc>,
        notes: Option<String>,
    },

    ActivityDeleted {
        segment_id: Uuid,
    },

    SessionEdited {
        started_at: DateTime<Utc>,
        ended_at: DateTime<Utc>,
    },
}

ActivityEvent tiene:

pub fn kind(&self) -> ActivityEventKind

y:

pub fn occurred_at(&self) -> DateTime<Utc>


=================================================
6. EVENT KIND
=================================================

Archivo:

src/domain/activity/event_kind.rs

Actualmente:

pub enum ActivityEventKind {
    SessionStarted,
    SessionPaused,
    SessionResumed,
    SessionCompleted,

    ActivitySelected,
    ActivityEdited,
    ActivityDeleted,
    ActivityStarted,

    SessionEdited,
}

NOTA:

ActivitySelected existe actualmente en ActivityEventKind pero no existe como variante de ActivityEventPayload.

No cambiar esto automáticamente.
Los tests estaban funcionando con esta situación.
Revisarlo posteriormente sólo si realmente es necesario.


=================================================
7. ACTIVITY SESSION
=================================================

ActivitySession es el agregado principal.

Responsabilidades:

- aplicar eventos
- mantener estado
- mantener segmentos
- validar transiciones
- validar invariantes temporales
- calcular duración
- rehidratar desde persistencia

Estados:

Started
Paused
Completed
Cancelled

Existe:

ActivitySession::apply(...)

y:

ActivitySession::rehydrate(...)

El dominio ya tiene pruebas unitarias y estaba funcionando correctamente.


=================================================
8. SESSION STATE
=================================================

Archivo:

src/domain/activity/session_state.rs

Estados:

pub enum SessionState {
    Started,
    Paused,
    Completed,
    Cancelled,
}

Implementa:

pause()
resume()
complete()
cancel()

y helpers:

is_active()
is_paused()
is_completed()
is_cancelled()
is_closed()

También implementa Display.

También se agregó conversión desde String/&str para poder rehidratar desde PostgreSQL.


=================================================
9. ESTRUCTURA ACTUAL DEL PROYECTO
=================================================

src/
├── application
│   ├── activity
│   │   ├── activity_event_repository.rs
│   │   ├── activity_session_repository.rs
│   │   ├── errors.rs
│   │   ├── mod.rs
│   │   ├── process_activity_events_request.rs
│   │   ├── process_activity_events_response.rs
│   │   ├── process_activity_events_use_case.rs
│   │   ├── process_activity_events_use_case_test.rs
│   │   └── tests
│   │       ├── in_memory_activity_event_repository.rs
│   │       ├── in_memory_activity_session_repository.rs
│   │       └── mod.rs
│   └── mod.rs
│
├── domain
│   ├── activity
│   │   ├── activity_event.rs
│   │   ├── activity_segment.rs
│   │   ├── activity_session.rs
│   │   ├── activity_session_test.rs
│   │   ├── errors.rs
│   │   ├── event_kind.rs
│   │   ├── mod.rs
│   │   ├── repository.rs
│   │   ├── repository_error.rs
│   │   └── session_state.rs
│   └── mod.rs
│
├── infrastructure
│   ├── mod.rs
│   └── persistence
│       ├── mapper.rs
│       ├── mod.rs
│       └── postgres
│           ├── activity_event_mapper.rs
│           ├── activity_event_repository.rs
│           ├── activity_session_mapper.rs
│           ├── activity_session_repository.rs
│           ├── mod.rs
│           ├── models.rs
│           └── persistence_service.rs
│
└── main.rs


=================================================
10. APPLICATION — SESSION REPOSITORY
=================================================

Archivo:

src/application/activity/activity_session_repository.rs

Este es un CONTRATO de Application.

No debe conocer SQLx.

Actualmente es async y aproximadamente tiene:

#[async_trait(?Send)]
pub trait ActivitySessionRepository {
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<ActivitySession>, RepositoryError>;

    async fn insert(
        &mut self,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError>;

    async fn update(
        &mut self,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError>;
}

IMPORTANTE:

Durante la migración a async_trait aparecieron problemas porque los repositorios in-memory usan RefCell.

Se decidió utilizar ?Send consistentemente donde corresponda para no introducir RwLock/Mutex solamente por los tests.

Actualmente cargo test volvió a compilar después de esos ajustes.


=================================================
11. APPLICATION — EVENT REPOSITORY
=================================================

Archivo:

src/application/activity/activity_event_repository.rs

Este contrato también se está migrando/implementando de forma async.

Operaciones:

exists(event_id)
save(event)

El objetivo es que Infrastructure implemente estas operaciones contra PostgreSQL.

Hay también:

src/application/activity/tests/in_memory_activity_event_repository.rs

que debe seguir implementando exactamente el mismo contrato para los tests.


=================================================
12. PROCESS ACTIVITY EVENTS USE CASE
=================================================

Archivo:

src/application/activity/process_activity_events_use_case.rs

Es el orquestador de Application.

Responsabilidades:

1. validar batch vacío
2. ordenar eventos
3. agrupar por session_id
4. comprobar idempotencia
5. cargar o crear sesión
6. aplicar eventos al agregado
7. persistir
8. construir ProcessActivityEventsResponse

NO debe contener SQLx.

El use case recibe repositorios mediante abstracciones.

Actualmente:

ProcessActivityEventsUseCase<'a, S, E>

mantiene referencias mutables a:

session_repository
event_repository

Debido a insert/update y migración async, execute terminó necesitando &mut self.

Los tests fueron ajustados usando:

let mut session_repository = ...
let mut event_repository = ...
let mut use_case = ...

IMPORTANTE:

No volver a cambiar esta lógica salvo que aparezca un error real.


=================================================
13. TESTS DE APPLICATION
=================================================

Ya existen pruebas para ProcessActivityEventsUseCase.

Entre otras cosas se ha probado:

- batch vacío
- idempotencia
- procesamiento de múltiples sesiones
- varios eventos
- comportamiento fail-all ante evento inválido

Un test importante que ya estaba funcionando:

execute_processes_multiple_sessions_in_same_batch

Antes de empezar la persistencia SQLx real, los tests de Application estaban pasando.

Después de la migración async se corrigieron los errores y cargo test volvió a compilar.


=================================================
14. POSTGRESQL — ACTIVITY SESSIONS
=================================================

Tabla existente relevante:

activity_sessions

Campos utilizados actualmente por el repository:

id
teacher_id
state
started_at
ended_at
total_duration_seconds
version
created_at
updated_at

Anteriormente había más columnas en una versión del esquema, pero los modelos/repositorios actuales deben verificarse contra el DDL real antes de agregar campos.


=================================================
15. POSTGRESQL — ACTIVITY SEGMENTS
=================================================

Existe:

activity_segments

Los segmentos tienen al menos:

id
session_id
activity_definition_id
started_at
ended_at
notes
version
created_at
updated_at

El SqlxActivitySessionRepository actualmente persiste los segmentos junto con la sesión.


=================================================
16. POSTGRESQL — ACTIVITY EVENTS
=================================================

DDL ACTUAL Y AUTORITATIVO:

CREATE TABLE public.activity_events (
    id uuid NOT NULL,
    session_id uuid NOT NULL,
    device_id varchar(100) NOT NULL,
    sequence_number int8 NOT NULL,
    event_type varchar(50) NOT NULL,
    occurred_at timestamptz NOT NULL,
    payload_json jsonb DEFAULT '{}'::jsonb NOT NULL,
    created_at timestamptz NOT NULL,
    metadata_json jsonb DEFAULT '{}'::jsonb NOT NULL,
    CONSTRAINT activity_events_pkey PRIMARY KEY (id)
);

Este DDL debe respetarse.


=================================================
17. MODELS.RS
=================================================

Archivo:

src/infrastructure/persistence/postgres/models.rs

Tenemos:

ActivitySessionRow
ActivitySegmentRow
ActivityEventRow

ActivityEventRow actual:

pub struct ActivityEventRow {
    pub id: Uuid,
    pub session_id: Uuid,
    pub device_id: String,
    pub sequence_number: i64,
    pub event_type: String,
    pub occurred_at: DateTime<Utc>,
    pub payload_json: Value,
    pub metadata_json: Value,
    pub created_at: DateTime<Utc>,
}

Este modelo coincide con activity_events.


=================================================
18. ACTIVITY SESSION MAPPER
=================================================

Archivo:

src/infrastructure/persistence/postgres/activity_session_mapper.rs

Ya está implementado.

Funciones importantes:

session_to_row(...)
segment_to_row(...)
segment_from_row(...)
session_from_rows(...)

session_from_rows:

- convierte state String -> SessionState
- reconstruye segmentos
- llama ActivitySession::rehydrate(...)

La conversión de errores del dominio se mapea a RepositoryError::MappingError.


=================================================
19. SQLX ACTIVITY SESSION REPOSITORY
=================================================

Archivo:

src/infrastructure/persistence/postgres/activity_session_repository.rs

Ya existe una implementación funcional bastante avanzada.

Struct:

pub struct SqlxActivitySessionRepository {
    pool: PgPool,
}

Tiene:

new(pool)

find_by_id(id)

insert(session)

update(session)

insert_segments(...)

La estrategia actual:

INSERT:
- abre transacción
- inserta activity_sessions
- inserta activity_segments
- commit

UPDATE:
- abre transacción
- actualiza activity_sessions
- elimina segmentos existentes
- vuelve a insertar los segmentos actuales
- commit

Actualmente insert_segments trabaja con PgConnection para evitar problemas de Executor de SQLx 0.8.x.

No cambiar esta estrategia ahora.
Primero queremos poner el servicio a funcionar.


=================================================
20. SQLX Y TRANSACCIONES
=================================================

Estamos usando SQLx 0.8.6.

Hubo varios problemas con:

Transaction<Postgres>
Executor
&mut *tx
&mut **tx

La solución actual en ActivitySessionRepository terminó utilizando PgConnection en el helper insert_segments y pasando la conexión obtenida de la Transaction.

NO hacer refactors genéricos con Executor en este momento.

El objetivo es estabilidad y terminar el Sprint.


=================================================
21. REPOSITORY ERROR
=================================================

Existe:

src/domain/activity/repository_error.rs

La infraestructura convierte sqlx::Error a RepositoryError.

Actualmente existe algo equivalente a:

impl From<sqlx::Error> for RepositoryError {
    fn from(error: sqlx::Error) -> Self {
        RepositoryError::DatabaseError(
            error.to_string()
        )
    }
}

También existe MappingError para errores de reconstrucción.


=================================================
22. PUNTO ACTUAL — ACTIVITY EVENT MAPPER
=================================================

Estamos exactamente implementando:

src/infrastructure/persistence/postgres/activity_event_mapper.rs

El archivo estaba vacío.

Se decidió que debe transformar:

ActivityEvent
      ↓
ActivityEventRow

Mapping:

metadata.id
    -> id

session_id
    -> session_id

metadata.device_id
    -> device_id

metadata.sequence_number
    -> sequence_number

metadata.occurred_at
    -> occurred_at

ActivityEventKind
    -> event_type

ActivityEventPayload
    -> payload_json

metadata_json
    -> {}

created_at
    -> Utc::now()

payload_json debe contener solamente los datos específicos de cada variante.

Ejemplo:

SessionResumed {
    segment_id,
    activity_definition_id
}

se almacena como:

event_type = "SessionResumed"

payload_json = {
    "segment_id": "...",
    "activity_definition_id": "..."
}


=================================================
23. ERROR MÁS RECIENTE
=================================================

Después de implementar event_to_row apareció:

ActivityEventKind doesn't implement std::fmt::Display

porque se intentó:

event.kind().to_string()

NO queremos usar:

format!("{:?}", event.kind())

para persistencia.

Se decidió mantener la conversión en Infrastructure mediante:

fn event_kind_to_string(
    kind: ActivityEventKind,
) -> String

con match explícito:

SessionStarted   -> "SessionStarted"
SessionPaused    -> "SessionPaused"
SessionResumed   -> "SessionResumed"
SessionCompleted -> "SessionCompleted"
ActivitySelected -> "ActivitySelected"
ActivityEdited   -> "ActivityEdited"
ActivityDeleted  -> "ActivityDeleted"
ActivityStarted  -> "ActivityStarted"
SessionEdited    -> "SessionEdited"

Luego:

event_type: event_kind_to_string(event.kind())

Esto evita introducir conocimiento de PostgreSQL/persistencia en el dominio.


=================================================
24. ACTIVITY EVENT MAPPER ESPERADO
=================================================

La implementación que estamos terminando conceptualmente es:

event_to_row(event)

y una función privada:

payload_to_json(payload)

Los payloads sin datos:

SessionStarted
SessionPaused
SessionCompleted

se almacenan como:

{}

ActivityStarted:

{
    "segment_id": ...,
    "activity_definition_id": ...
}

SessionResumed:

{
    "segment_id": ...,
    "activity_definition_id": ...
}

ActivityEdited:

{
    "segment_id": ...,
    "activity_definition_id": ...,
    "started_at": ...,
    "ended_at": ...,
    "notes": ...
}

ActivityDeleted:

{
    "segment_id": ...
}

SessionEdited:

{
    "started_at": ...,
    "ended_at": ...
}


=================================================
25. SIGUIENTE PASO EXACTO
=================================================

Una vez activity_event_mapper.rs compile y los tests sigan pasando:

IMPLEMENTAR:

src/infrastructure/persistence/postgres/activity_event_repository.rs

Actualmente el struct ya está pensado alrededor de una transacción:

SqlxActivityEventRepository

El repository debe implementar:

exists(event_id)

y:

save(event)

contra activity_events.

save() debe usar:

event_to_row(event)

y ejecutar el INSERT correspondiente.

exists() debe consultar por:

activity_events.id

IMPORTANTE:

Revisar primero el código actual del archivo antes de modificarlo.
No asumir firmas.


=================================================
26. DESPUÉS DEL EVENT REPOSITORY
=================================================

Una vez funcionando SqlxActivityEventRepository:

1. terminar PersistenceService / UnitOfWork
2. asegurar transacción compartida para:
   - activity_sessions
   - activity_segments
   - activity_events
3. conectar ProcessActivityEventsUseCase con persistencia PostgreSQL
4. tests de integración contra PostgreSQL
5. después implementar interfaz HTTP:
   POST /activity-events/batch
6. DTOs HTTP
7. mapping DTO -> Domain
8. response HTTP


=================================================
27. FASES / SPRINT ACTUAL
=================================================

El dominio está prácticamente terminado.

Application ya tiene:

- ProcessActivityEventsUseCase
- repositories como abstracciones
- request/response
- tests in-memory

Estamos en la fase de Infrastructure/Persistence.

Objetivo inmediato:

TERMINAR REPOSITORIOS SQLX Y UNIT OF WORK.

Después:

INTERFAZ REST.


=================================================
28. REGLAS PARA CONTINUAR EL DESARROLLO
=================================================

MUY IMPORTANTE PARA CODEX:

1. Antes de modificar código, inspecciona los archivos reales del repositorio.

2. No inventes estructuras si ya existen.

3. No rediseñes el dominio.

4. No agregues patrones arquitectónicos nuevos salvo que sean imprescindibles para corregir un error.

5. Mantén estrictamente:

Domain
    ↓
Application
    ↓
Infrastructure

Domain NO conoce SQLx.

Application NO conoce SQLx.

Infrastructure sí conoce SQLx/PostgreSQL.

6. Cuando propongas modificar código, indica SIEMPRE la ruta del archivo.

7. Haz cambios pequeños y compilables.

8. Después de cada cambio relevante ejecutar:

cargo test

9. Si cargo test falla, corregir primero los errores existentes antes de continuar.

10. No hacer "mejoras" adicionales mientras terminamos la implementación.

11. No sustituir decisiones ya tomadas simplemente porque exista otra forma más elegante.

12. SQLx actual es 0.8.6: verificar APIs reales de esa versión.

13. Respetar el DDL actual de PostgreSQL.

14. Preservar los tests existentes.

15. No eliminar comportamiento solamente para hacer que compile.


=================================================
29. PRIORIDAD ACTUAL
=================================================

La prioridad NO es optimizar ni generalizar.

La prioridad es:

1. mantener la persistencia PostgreSQL funcionando
2. mantener POST /activity-events/batch funcionando
3. poder enviar batches reales desde clientes HTTP
4. comprobar en PostgreSQL:
   - session
   - segments
   - events
5. mantener cargo test verde


=================================================
30. INSTRUCCIÓN HISTÓRICA — FASE 3
=================================================

Esta instrucción correspondía al trabajo previo sobre persistencia SQLx.

La implementación de activity_event_mapper.rs, activity_event_repository.rs,
PersistenceService y la transacción compartida ya está terminada y validada.

La restricción anterior de no avanzar a HTTP ya no está vigente porque la fase 3
fue completada antes de iniciar la interfaz Axum.


=================================================
31. ESTADO ACTUAL — FASE 3 COMPLETADA
=================================================

La fase de Infrastructure/Persistence PostgreSQL quedó completada y validada.

Implementado:

- SqlxActivitySessionRepository.
- SqlxActivityEventRepository.
- mapeo de sesiones, segmentos y eventos.
- persistencia de activity_sessions.
- persistencia de activity_segments.
- persistencia histórica de activity_events.
- PersistenceService como coordinador transaccional.
- una única transacción compartida para sesiones, segmentos y eventos.
- commit cuando el batch termina correctamente.
- rollback cuando el procesamiento o la persistencia falla.
- idempotencia real por activity_events.id.
- rehidratación de ActivitySession y sus segmentos.
- actualización de sesiones mediante batches posteriores.

El esquema PostgreSQL de referencia está documentado en:

docs/database/schema.sql

Los tests de integración PostgreSQL están en:

src/infrastructure/persistence/postgres/integration_test.rs

Cobertura verificada:

- sesión abierta con total_duration_seconds NULL.
- persistencia de sesión, segmento y eventos.
- idempotencia al reenviar el mismo event_id.
- rollback completo ante error de persistencia.
- rehidratación de sesión y segmentos.
- actualización mediante un segundo batch.
- conservación del historial de eventos.
- ausencia de segmentos duplicados después de actualizar.

Resultado verificado al cerrar la fase:

- 25 tests ejecutados.
- 25 tests aprobados.
- 0 tests fallidos.


=================================================
32. EJECUCIÓN DE TESTS
=================================================

Los tests de integración leen la conexión desde:

TEST_DATABASE_URL

definida localmente en el archivo .env, el cual no debe versionarse.

Para evitar interferencias entre pruebas que comparten la misma base PostgreSQL,
ejecutar la suite secuencialmente con:

cargo test -- --test-threads=1

Antes de ejecutar, la base indicada por TEST_DATABASE_URL debe existir y contener
el esquema documentado en docs/database/schema.sql.


=================================================
33. ESTADO ACTUAL — FASE 4 COMPLETADA
=================================================

La interfaz HTTP fue implementada con Axum.

Implementado:

- DTO de entrada para batches de eventos.
- discriminador JSON event_type.
- mapping DTO -> ProcessActivityEventsRequest y ActivityEvent.
- DTO de respuesta HTTP.
- endpoint POST /activity-events/batch.
- router y handler Axum.
- invocación de PersistenceService desde el handler.
- respuesta con accepted, ignored y rejected.
- errores de dominio y batch vacío como HTTP 400.
- sesión inexistente como HTTP 404.
- errores internos de persistencia como HTTP 500 sin exponer detalles.
- JSON inválido como HTTP 422 mediante Axum.

El servidor lee:

- DATABASE_URL para la conexión PostgreSQL.
- SERVER_ADDRESS para la dirección HTTP.

Si SERVER_ADDRESS no está definido, se utiliza:

127.0.0.1:3000

El endpoint está disponible en:

POST /activity-events/batch

Para iniciar el servicio:

cargo run

La interfaz fue probada manualmente desde Postman y funciona correctamente.


=================================================
34. AJUSTE DE CONCURRENCIA PARA AXUM
=================================================

Axum exige que los futures de sus handlers implementen Send.

Para cumplir este requisito sin cambiar el comportamiento funcional:

- los contratos async_trait dejaron de usar ?Send.
- los repositorios PostgreSQL comparten la transacción mediante tokio::sync::Mutex.
- los repositorios in-memory usan std::sync::Mutex.
- se conservaron las firmas funcionales, consultas SQL y semántica transaccional.


=================================================
35. PRUEBAS HTTP
=================================================

Los tests de DTOs y router están en:

src/interfaces/http/activity_events_dto_test.rs
src/interfaces/http/router_test.rs

Cobertura HTTP verificada:

- deserialización y mapping DTO -> Domain.
- rechazo de event_type desconocido.
- ruta inexistente.
- batch válido desde HTTP hasta PostgreSQL.
- respuesta accepted, ignored y rejected.
- idempotencia HTTP al reenviar event_id.
- HTTP 400 y rollback ante batch inválido.
- persistencia de sesión, segmentos y eventos desde el endpoint.

Resultado actual verificado:

- 32 tests ejecutados.
- 32 tests aprobados.
- 0 tests fallidos.

La suite completa debe continuar ejecutándose secuencialmente con:

cargo test -- --test-threads=1
