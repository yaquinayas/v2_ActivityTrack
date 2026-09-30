-- public.teachers definition

CREATE TABLE public.teachers (
	id uuid NOT NULL,
	email varchar(255) NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	updated_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT teachers_pkey PRIMARY KEY (id)
);
CREATE UNIQUE INDEX uq_teachers_email_ci ON public.teachers USING btree (LOWER(email));

-- public.activity_sessions definition

-- Drop table

-- DROP TABLE public.activity_sessions;

CREATE TABLE public.activity_sessions (
	id uuid NOT NULL,
	teacher_id uuid NOT NULL,
	teaching_context_id uuid NOT NULL,
	state text NOT NULL,
	started_at timestamptz NOT NULL,
	ended_at timestamptz NULL,
	total_duration_seconds int8 NULL,
	"version" int4 DEFAULT 1 NOT NULL,
	created_at timestamptz NOT NULL,
	updated_at timestamptz NOT NULL,
	CONSTRAINT activity_sessions_pkey PRIMARY KEY (id)
);
CREATE INDEX idx_activity_session_teacher ON public.activity_sessions USING btree (teacher_id);
CREATE INDEX idx_activity_sessions_started_at ON public.activity_sessions USING btree (started_at);
CREATE INDEX idx_activity_sessions_state ON public.activity_sessions USING btree (state);
CREATE INDEX idx_activity_sessions_teacher_id ON public.activity_sessions USING btree (teacher_id);
CREATE INDEX idx_activity_sessions_updated_at ON public.activity_sessions USING btree (updated_at);
CREATE UNIQUE INDEX uq_activity_session_id_version ON public.activity_sessions USING btree (id, version);

-- public.activity_segments definition

-- Drop table

-- DROP TABLE public.activity_segments;

CREATE TABLE public.activity_segments (
	id uuid NOT NULL,
	session_id uuid NOT NULL,
	activity_definition_id uuid NOT NULL,
	started_at timestamptz NOT NULL,
	ended_at timestamptz NULL,
	notes text NULL,
	"version" int4 DEFAULT 1 NOT NULL,
	created_at timestamptz NOT NULL,
	updated_at timestamptz NOT NULL,
	CONSTRAINT activity_segments_pkey PRIMARY KEY (id)
);
CREATE INDEX idx_activity_segments_activity ON public.activity_segments USING btree (activity_definition_id);
CREATE INDEX idx_activity_segments_session ON public.activity_segments USING btree (session_id);
CREATE INDEX idx_activity_segments_started_at ON public.activity_segments USING btree (started_at);


-- public.activity_segments foreign keys

ALTER TABLE public.activity_segments ADD CONSTRAINT fk_activity_segments_activity_definition FOREIGN KEY (activity_definition_id) REFERENCES public.activity_definitions(id);
ALTER TABLE public.activity_segments ADD CONSTRAINT fk_activity_segments_session FOREIGN KEY (session_id) REFERENCES public.activity_sessions(id) ON DELETE CASCADE;

-- public.activity_events definition

-- Drop table

-- DROP TABLE public.activity_events;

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
CREATE UNIQUE INDEX idx_activity_events_device_sequence ON public.activity_events USING btree (device_id, sequence_number);
CREATE INDEX idx_activity_events_occurred_at ON public.activity_events USING btree (occurred_at);
CREATE INDEX idx_activity_events_session ON public.activity_events USING btree (session_id);


-- public.activity_events foreign keys

ALTER TABLE public.activity_events ADD CONSTRAINT fk_activity_events_session FOREIGN KEY (session_id) REFERENCES public.activity_sessions(id) ON DELETE CASCADE;

-- public.activity_definitions definition

-- Drop table

-- DROP TABLE public.activity_definitions;

CREATE TABLE public.activity_definitions (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	code varchar(100) NOT NULL,
	"name" varchar(255) NOT NULL,
	description text NULL,
	active bool DEFAULT true NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	updated_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT activity_definitions_code_key UNIQUE (code),
	CONSTRAINT activity_definitions_pkey PRIMARY KEY (id)
);


CREATE TABLE activity_suggestions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    teacher_id UUID NOT NULL,
    category_id UUID NOT NULL,
    teaching_context_id UUID NOT NULL,
    proposed_name VARCHAR(255) NOT NULL,
    proposed_description TEXT,
    status VARCHAR(30) NOT NULL DEFAULT 'Pending',
    review_comment TEXT,
    reviewed_at TIMESTAMPTZ,
    reviewed_by UUID,
    created_activity_definition_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
ALTER TABLE activity_suggestions
ADD CONSTRAINT chk_activity_suggestion_status
CHECK (
    status IN (
        'Pending',
        'Approved',
        'Rejected',
        'Cancelled'
    )
);

CREATE TABLE teacher_onboarding (
    teacher_id UUID PRIMARY KEY,
    initial_survey_status VARCHAR(30) NOT NULL DEFAULT 'Pending',
    completed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
ALTER TABLE teacher_onboarding
ADD CONSTRAINT chk_initial_survey_status
CHECK (initial_survey_status IN ('Pending', 'Completed'));


CREATE INDEX idx_activity_suggestions_teacher_id
    ON activity_suggestions (teacher_id);

CREATE INDEX idx_activity_suggestions_status
    ON activity_suggestions (status);

ALTER TABLE activity_suggestions
ADD CONSTRAINT fk_activity_suggestions_activity_definition
FOREIGN KEY (created_activity_definition_id)
REFERENCES activity_definitions(id);

ALTER TABLE activity_sessions
ADD COLUMN capture_mode VARCHAR(20) NOT NULL DEFAULT 'LIVE';

ALTER TABLE activity_sessions
ADD CONSTRAINT chk_activity_sessions_capture_mode
CHECK (capture_mode IN ('LIVE', 'RETROSPECTIVE'));


-- public.academic_period_types definition

CREATE TABLE public.academic_period_types (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	code varchar(100) NOT NULL,
	name varchar(255) NOT NULL,
	active bool DEFAULT true NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	updated_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT academic_period_types_pkey PRIMARY KEY (id)
);

CREATE UNIQUE INDEX uq_academic_period_types_code_ci
    ON public.academic_period_types (LOWER(code));

CREATE UNIQUE INDEX uq_academic_period_types_name_ci
    ON public.academic_period_types (LOWER(name));

CREATE INDEX idx_academic_period_types_active
    ON public.academic_period_types (active);


-- public.academic_periods definition

CREATE TABLE public.academic_periods (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	code varchar(100) NOT NULL,
	label varchar(255) NOT NULL,
	academic_period_type_id uuid NOT NULL,
	start_date date NOT NULL,
	end_date date NOT NULL,
	active bool DEFAULT true NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	updated_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT academic_periods_pkey PRIMARY KEY (id),
	CONSTRAINT chk_academic_periods_date_range CHECK (start_date <= end_date),
	CONSTRAINT fk_academic_periods_type FOREIGN KEY (academic_period_type_id)
		REFERENCES public.academic_period_types(id)
);

CREATE UNIQUE INDEX uq_academic_periods_code_ci
    ON public.academic_periods (LOWER(code));

CREATE INDEX idx_academic_periods_type
    ON public.academic_periods (academic_period_type_id);

CREATE INDEX idx_academic_periods_active_dates
    ON public.academic_periods (active, start_date, end_date);


-- public.courses definition

CREATE TABLE public.courses (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	code varchar(100) NOT NULL,
	name varchar(255) NOT NULL,
	active bool DEFAULT true NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	updated_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT courses_pkey PRIMARY KEY (id)
);

CREATE UNIQUE INDEX uq_courses_code_ci
    ON public.courses (LOWER(code));

CREATE INDEX idx_courses_active
    ON public.courses (active);


-- public.groups definition

CREATE TABLE public.groups (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	course_id uuid NOT NULL,
	code varchar(100) NOT NULL,
	name varchar(255) NOT NULL,
	active bool DEFAULT true NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	updated_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT groups_pkey PRIMARY KEY (id),
	CONSTRAINT fk_groups_course FOREIGN KEY (course_id)
		REFERENCES public.courses(id)
);

CREATE UNIQUE INDEX uq_groups_course_code_ci
    ON public.groups (course_id, LOWER(code));

CREATE INDEX idx_groups_course
    ON public.groups (course_id);

CREATE INDEX idx_groups_active
    ON public.groups (active);


-- public.teaching_contexts definition

CREATE TABLE public.teaching_contexts (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	teacher_id uuid NOT NULL,
	academic_period_id uuid NOT NULL,
	group_id uuid NOT NULL,
	active bool DEFAULT true NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	updated_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT teaching_contexts_pkey PRIMARY KEY (id),
	CONSTRAINT fk_teaching_contexts_period FOREIGN KEY (academic_period_id)
		REFERENCES public.academic_periods(id),
	CONSTRAINT fk_teaching_contexts_group FOREIGN KEY (group_id)
		REFERENCES public.groups(id),
	CONSTRAINT uq_teaching_contexts_teacher_period_group
		UNIQUE (teacher_id, academic_period_id, group_id)
);

CREATE INDEX idx_teaching_contexts_teacher
    ON public.teaching_contexts (teacher_id);

CREATE INDEX idx_teaching_contexts_period
    ON public.teaching_contexts (academic_period_id);

CREATE INDEX idx_teaching_contexts_group
    ON public.teaching_contexts (group_id);

CREATE INDEX idx_teaching_contexts_active
    ON public.teaching_contexts (active);

-- public.pedagogical_models definition

CREATE TABLE public.pedagogical_models (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	code varchar(100) NOT NULL,
	name varchar(255) NOT NULL,
	active bool DEFAULT true NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	updated_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT pedagogical_models_pkey PRIMARY KEY (id)
);

CREATE UNIQUE INDEX uq_pedagogical_models_code_ci
    ON public.pedagogical_models (LOWER(code));

CREATE INDEX idx_pedagogical_models_active
    ON public.pedagogical_models (active);

INSERT INTO public.pedagogical_models (code, name)
VALUES ('ADDIE', 'ADDIE')
ON CONFLICT DO NOTHING;

-- public.activity_categories definition

CREATE TABLE public.activity_categories (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	model_id uuid NOT NULL,
	code varchar(100) NOT NULL,
	name varchar(255) NOT NULL,
	sort_order int4 NOT NULL,
	active bool DEFAULT true NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	updated_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT activity_categories_pkey PRIMARY KEY (id),
	CONSTRAINT chk_activity_categories_sort_order CHECK (sort_order > 0),
	CONSTRAINT fk_activity_categories_model FOREIGN KEY (model_id)
		REFERENCES public.pedagogical_models(id),
	CONSTRAINT uq_activity_categories_id_model UNIQUE (id, model_id),
	CONSTRAINT uq_activity_categories_model_sort UNIQUE (model_id, sort_order)
);

CREATE UNIQUE INDEX uq_activity_categories_model_code_ci
    ON public.activity_categories (model_id, LOWER(code));

CREATE INDEX idx_activity_categories_model
    ON public.activity_categories (model_id);

CREATE INDEX idx_activity_categories_active
    ON public.activity_categories (active);

INSERT INTO public.activity_categories (model_id, code, name, sort_order)
SELECT model.id, seed.code, seed.name, seed.sort_order
FROM public.pedagogical_models AS model
CROSS JOIN (
    VALUES
        ('ANALYSIS', 'Análisis', 1),
        ('DESIGN', 'Diseño', 2),
        ('DEVELOPMENT', 'Desarrollo', 3),
        ('IMPLEMENTATION', 'Implementación', 4),
        ('EVALUATION', 'Evaluación', 5)
) AS seed(code, name, sort_order)
WHERE LOWER(model.code) = 'addie'
ON CONFLICT DO NOTHING;

-- public.activity_catalog_entries definition

CREATE TABLE public.activity_catalog_entries (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	activity_id uuid NOT NULL,
	model_id uuid NOT NULL,
	category_id uuid NOT NULL,
	active bool DEFAULT true NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	updated_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT activity_catalog_entries_pkey PRIMARY KEY (id),
	CONSTRAINT uq_activity_catalog_entries_activity UNIQUE (activity_id),
	CONSTRAINT fk_activity_catalog_entries_activity FOREIGN KEY (activity_id)
		REFERENCES public.activity_definitions(id),
	CONSTRAINT fk_activity_catalog_entries_model FOREIGN KEY (model_id)
		REFERENCES public.pedagogical_models(id),
	CONSTRAINT fk_activity_catalog_entries_category_model
		FOREIGN KEY (category_id, model_id)
		REFERENCES public.activity_categories(id, model_id)
);

CREATE INDEX idx_activity_catalog_entries_model
    ON public.activity_catalog_entries (model_id);

CREATE INDEX idx_activity_catalog_entries_category
    ON public.activity_catalog_entries (category_id);

CREATE INDEX idx_activity_catalog_entries_active
    ON public.activity_catalog_entries (active);

ALTER TABLE public.activity_suggestions
ADD CONSTRAINT fk_activity_suggestions_category
FOREIGN KEY (category_id) REFERENCES public.activity_categories(id);

CREATE INDEX idx_activity_suggestions_category
    ON public.activity_suggestions (category_id);

-- public.activity_availabilities definition

CREATE TABLE public.activity_availabilities (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	activity_id uuid NOT NULL,
	academic_period_id uuid NOT NULL,
	group_id uuid NOT NULL,
	active bool DEFAULT true NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	updated_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT activity_availabilities_pkey PRIMARY KEY (id),
	CONSTRAINT uq_activity_availabilities_activity_period_group
		UNIQUE (activity_id, academic_period_id, group_id),
	CONSTRAINT fk_activity_availabilities_activity FOREIGN KEY (activity_id)
		REFERENCES public.activity_definitions(id),
	CONSTRAINT fk_activity_availabilities_period FOREIGN KEY (academic_period_id)
		REFERENCES public.academic_periods(id),
	CONSTRAINT fk_activity_availabilities_group FOREIGN KEY (group_id)
		REFERENCES public.groups(id)
);

CREATE INDEX idx_activity_availabilities_activity
    ON public.activity_availabilities (activity_id);
CREATE INDEX idx_activity_availabilities_period
    ON public.activity_availabilities (academic_period_id);
CREATE INDEX idx_activity_availabilities_group
    ON public.activity_availabilities (group_id);
CREATE INDEX idx_activity_availabilities_active
    ON public.activity_availabilities (active);

ALTER TABLE public.activity_sessions
ADD CONSTRAINT fk_activity_sessions_teaching_context
FOREIGN KEY (teaching_context_id) REFERENCES public.teaching_contexts(id);

CREATE INDEX idx_activity_sessions_teaching_context
    ON public.activity_sessions (teaching_context_id);

ALTER TABLE public.activity_suggestions
ADD CONSTRAINT fk_activity_suggestions_teaching_context
FOREIGN KEY (teaching_context_id) REFERENCES public.teaching_contexts(id);

CREATE INDEX idx_activity_suggestions_teaching_context
    ON public.activity_suggestions (teaching_context_id);
