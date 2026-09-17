--
-- PostgreSQL database dump
--

-- Dumped from database version 14.17 (Homebrew)
-- Dumped by pg_dump version 14.17 (Homebrew)

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

--
-- Name: uuid-ossp; Type: EXTENSION; Schema: -; Owner: -
--

CREATE EXTENSION IF NOT EXISTS "uuid-ossp" WITH SCHEMA public;


--
-- Name: EXTENSION "uuid-ossp"; Type: COMMENT; Schema: -; Owner: -
--

COMMENT ON EXTENSION "uuid-ossp" IS 'generate universally unique identifiers (UUIDs)';


--
-- Name: activity_session_state; Type: TYPE; Schema: public; Owner: -
--

CREATE TYPE public.activity_session_state AS ENUM (
    'Started',
    'Paused',
    'Completed',
    'Cancelled'
);


--
-- Name: session_source; Type: TYPE; Schema: public; Owner: -
--

CREATE TYPE public.session_source AS ENUM (
    'Manual',
    'Mobile',
    'Desktop',
    'Wearable',
    'Api'
);


--
-- Name: telemetry_session_status; Type: TYPE; Schema: public; Owner: -
--

CREATE TYPE public.telemetry_session_status AS ENUM (
    'ACTIVE',
    'COMPLETED',
    'CRASHED'
);


--
-- Name: telemetry_source; Type: TYPE; Schema: public; Owner: -
--

CREATE TYPE public.telemetry_source AS ENUM (
    'BROWSER',
    'DESKTOP',
    'MOBILE',
    'WEARABLE',
    'API'
);


SET default_tablespace = '';

SET default_table_access_method = heap;

--
-- Name: _sqlx_migrations; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public._sqlx_migrations (
    version bigint NOT NULL,
    description text NOT NULL,
    installed_on timestamp with time zone DEFAULT now() NOT NULL,
    success boolean NOT NULL,
    checksum bytea NOT NULL,
    execution_time bigint NOT NULL
);


--
-- Name: academic_period_types; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.academic_period_types (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    code character varying(100) NOT NULL,
    name character varying(255) NOT NULL,
    active boolean DEFAULT true NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: academic_periods; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.academic_periods (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    code character varying(100) NOT NULL,
    label character varying(255) NOT NULL,
    academic_period_type_id uuid NOT NULL,
    start_date date NOT NULL,
    end_date date NOT NULL,
    active boolean DEFAULT true NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT chk_academic_periods_date_range CHECK ((start_date <= end_date))
);


--
-- Name: activity_availabilities; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.activity_availabilities (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    activity_id uuid NOT NULL,
    academic_period_id uuid NOT NULL,
    group_id uuid NOT NULL,
    active boolean DEFAULT true NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: activity_catalog_entries; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.activity_catalog_entries (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    activity_id uuid NOT NULL,
    model_id uuid NOT NULL,
    category_id uuid NOT NULL,
    active boolean DEFAULT true NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: activity_categories; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.activity_categories (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    model_id uuid NOT NULL,
    code character varying(100) NOT NULL,
    name character varying(255) NOT NULL,
    sort_order integer NOT NULL,
    active boolean DEFAULT true NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT chk_activity_categories_sort_order CHECK ((sort_order > 0))
);


--
-- Name: activity_definitions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.activity_definitions (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    code character varying(100) NOT NULL,
    name character varying(255) NOT NULL,
    description text,
    active boolean DEFAULT true NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: activity_events; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.activity_events (
    id uuid NOT NULL,
    session_id uuid NOT NULL,
    device_id character varying(100) NOT NULL,
    sequence_number bigint NOT NULL,
    event_type character varying(50) NOT NULL,
    occurred_at timestamp with time zone NOT NULL,
    payload_json jsonb DEFAULT '{}'::jsonb NOT NULL,
    created_at timestamp with time zone NOT NULL,
    metadata_json jsonb DEFAULT '{}'::jsonb NOT NULL
);


--
-- Name: activity_segments; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.activity_segments (
    id uuid NOT NULL,
    session_id uuid NOT NULL,
    activity_definition_id uuid NOT NULL,
    started_at timestamp with time zone NOT NULL,
    ended_at timestamp with time zone,
    notes text,
    version integer DEFAULT 1 NOT NULL,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL
);


--
-- Name: activity_sessions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.activity_sessions (
    id uuid NOT NULL,
    teacher_id uuid NOT NULL,
    state text NOT NULL,
    started_at timestamp with time zone NOT NULL,
    ended_at timestamp with time zone,
    total_duration_seconds bigint,
    version integer DEFAULT 1 NOT NULL,
    created_at timestamp with time zone NOT NULL,
    updated_at timestamp with time zone NOT NULL,
    capture_mode character varying(20) DEFAULT 'LIVE'::character varying NOT NULL,
    teaching_context_id uuid NOT NULL,
    CONSTRAINT chk_activity_sessions_capture_mode CHECK (((capture_mode)::text = ANY ((ARRAY['LIVE'::character varying, 'RETROSPECTIVE'::character varying])::text[])))
);


--
-- Name: activity_suggestions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.activity_suggestions (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    teacher_id uuid NOT NULL,
    proposed_name character varying(255) NOT NULL,
    proposed_description text,
    status character varying(30) DEFAULT 'Pending'::character varying NOT NULL,
    review_comment text,
    reviewed_at timestamp with time zone,
    reviewed_by uuid,
    created_activity_definition_id uuid,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    category_id uuid NOT NULL,
    teaching_context_id uuid NOT NULL,
    CONSTRAINT chk_activity_suggestion_status CHECK (((status)::text = ANY ((ARRAY['Pending'::character varying, 'Approved'::character varying, 'Rejected'::character varying, 'Cancelled'::character varying])::text[])))
);


--
-- Name: courses; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.courses (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    code character varying(100) NOT NULL,
    name character varying(255) NOT NULL,
    active boolean DEFAULT true NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: groups; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.groups (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    course_id uuid NOT NULL,
    code character varying(100) NOT NULL,
    name character varying(255) NOT NULL,
    active boolean DEFAULT true NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: health_data_deletions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.health_data_deletions (
    teacher_id uuid NOT NULL,
    data_type text NOT NULL,
    source_record_id text NOT NULL,
    deleted_at timestamp with time zone NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    source text NOT NULL,
    CONSTRAINT chk_health_data_deletions_source_id CHECK ((btrim(source_record_id) <> ''::text)),
    CONSTRAINT health_data_deletions_data_type_check CHECK ((data_type = ANY (ARRAY['HEART_RATE'::text, 'STEPS'::text]))),
    CONSTRAINT health_data_deletions_source_check CHECK ((source = ANY (ARRAY['HEALTH_CONNECT'::text, 'APPLE_HEALTH'::text])))
);


--
-- Name: health_data_records; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.health_data_records (
    id uuid NOT NULL,
    teacher_id uuid NOT NULL,
    data_type text NOT NULL,
    source_record_id text NOT NULL,
    source_modified_at timestamp with time zone,
    client_record_id text,
    client_record_version bigint,
    start_at timestamp with time zone NOT NULL,
    end_at timestamp with time zone NOT NULL,
    start_zone_offset_seconds integer,
    end_zone_offset_seconds integer,
    source text NOT NULL,
    data_origin text NOT NULL,
    recording_method text NOT NULL,
    device jsonb,
    metadata_json jsonb NOT NULL,
    raw_payload_json jsonb NOT NULL,
    quality_flags text[] DEFAULT '{}'::text[] NOT NULL,
    recorded_at timestamp with time zone DEFAULT now() NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    source_sync_identifier text,
    source_sync_version bigint,
    CONSTRAINT chk_health_data_records_data_origin CHECK ((btrim(data_origin) <> ''::text)),
    CONSTRAINT chk_health_data_records_metadata_object CHECK ((jsonb_typeof(metadata_json) = 'object'::text)),
    CONSTRAINT chk_health_data_records_raw_payload_object CHECK ((jsonb_typeof(raw_payload_json) = 'object'::text)),
    CONSTRAINT chk_health_data_records_source_id CHECK ((btrim(source_record_id) <> ''::text)),
    CONSTRAINT health_data_records_data_type_check CHECK ((data_type = ANY (ARRAY['HEART_RATE'::text, 'STEPS'::text]))),
    CONSTRAINT health_data_records_recording_method_check CHECK ((recording_method = ANY (ARRAY['UNKNOWN'::text, 'ACTIVELY_RECORDED'::text, 'AUTOMATICALLY_RECORDED'::text, 'MANUAL_ENTRY'::text]))),
    CONSTRAINT health_data_records_source_check CHECK ((source = ANY (ARRAY['HEALTH_CONNECT'::text, 'APPLE_HEALTH'::text])))
);


--
-- Name: heart_rate_samples; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.heart_rate_samples (
    health_data_record_id uuid NOT NULL,
    sample_index integer NOT NULL,
    occurred_at timestamp with time zone NOT NULL,
    beats_per_minute numeric NOT NULL,
    CONSTRAINT heart_rate_samples_sample_index_check CHECK ((sample_index >= 0))
);


--
-- Name: pedagogical_models; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.pedagogical_models (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    code character varying(100) NOT NULL,
    name character varying(255) NOT NULL,
    active boolean DEFAULT true NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: step_records; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.step_records (
    health_data_record_id uuid NOT NULL,
    count numeric NOT NULL
);


--
-- Name: teacher_onboarding; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.teacher_onboarding (
    teacher_id uuid NOT NULL,
    initial_survey_status character varying(30) DEFAULT 'Pending'::character varying NOT NULL,
    completed_at timestamp with time zone,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT chk_initial_survey_status CHECK (((initial_survey_status)::text = ANY ((ARRAY['Pending'::character varying, 'Completed'::character varying])::text[])))
);


--
-- Name: COLUMN teacher_onboarding.initial_survey_status; Type: COMMENT; Schema: public; Owner: -
--

COMMENT ON COLUMN public.teacher_onboarding.initial_survey_status IS 'Pending or Completed';


--
-- Name: teaching_contexts; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.teaching_contexts (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    teacher_id uuid NOT NULL,
    academic_period_id uuid NOT NULL,
    group_id uuid NOT NULL,
    active boolean DEFAULT true NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: telemetry_classification_rules; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.telemetry_classification_rules (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    rule_name character varying(255) NOT NULL,
    application_name character varying(255),
    domain character varying(255),
    category character varying(100) NOT NULL,
    priority integer DEFAULT 0 NOT NULL,
    active boolean DEFAULT true NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: telemetry_classifications; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.telemetry_classifications (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    telemetry_timeline_entry_id uuid NOT NULL,
    category character varying(100) NOT NULL,
    confidence numeric(5,2) NOT NULL,
    classified_by character varying(50) NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: telemetry_definitions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.telemetry_definitions (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    code character varying(100) NOT NULL,
    name character varying(255) NOT NULL,
    description text,
    active boolean DEFAULT true NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: telemetry_sessions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.telemetry_sessions (
    id uuid NOT NULL,
    teacher_id uuid NOT NULL,
    telemetry_definition_id uuid NOT NULL,
    source public.telemetry_source NOT NULL,
    status public.telemetry_session_status NOT NULL,
    device_id character varying(255),
    context_json jsonb DEFAULT '{}'::jsonb NOT NULL,
    started_at timestamp with time zone NOT NULL,
    ended_at timestamp with time zone,
    total_duration_seconds bigint DEFAULT 0 NOT NULL,
    version bigint DEFAULT 1 NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: telemetry_timeline_entries; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.telemetry_timeline_entries (
    id uuid DEFAULT public.uuid_generate_v4() NOT NULL,
    telemetry_session_id uuid NOT NULL,
    occurred_at timestamp with time zone NOT NULL,
    event_type character varying(100) NOT NULL,
    application_name character varying(255) NOT NULL,
    url text,
    domain character varying(255),
    metadata_json jsonb DEFAULT '{}'::jsonb NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: telemetry_usage_segments; Type: VIEW; Schema: public; Owner: -
--

CREATE VIEW public.telemetry_usage_segments AS
 SELECT t.id,
    ts.teacher_id,
    t.application_name,
    t.domain,
    t.url,
    t.occurred_at AS started_at,
    lead(t.occurred_at) OVER (PARTITION BY ts.teacher_id ORDER BY t.occurred_at) AS ended_at
   FROM (public.telemetry_timeline_entries t
     JOIN public.telemetry_sessions ts ON ((ts.id = t.telemetry_session_id)));


--
-- Name: _sqlx_migrations _sqlx_migrations_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public._sqlx_migrations
    ADD CONSTRAINT _sqlx_migrations_pkey PRIMARY KEY (version);


--
-- Name: academic_period_types academic_period_types_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.academic_period_types
    ADD CONSTRAINT academic_period_types_pkey PRIMARY KEY (id);


--
-- Name: academic_periods academic_periods_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.academic_periods
    ADD CONSTRAINT academic_periods_pkey PRIMARY KEY (id);


--
-- Name: activity_availabilities activity_availabilities_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_availabilities
    ADD CONSTRAINT activity_availabilities_pkey PRIMARY KEY (id);


--
-- Name: activity_catalog_entries activity_catalog_entries_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_catalog_entries
    ADD CONSTRAINT activity_catalog_entries_pkey PRIMARY KEY (id);


--
-- Name: activity_categories activity_categories_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_categories
    ADD CONSTRAINT activity_categories_pkey PRIMARY KEY (id);


--
-- Name: activity_definitions activity_definitions_code_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_definitions
    ADD CONSTRAINT activity_definitions_code_key UNIQUE (code);


--
-- Name: activity_definitions activity_definitions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_definitions
    ADD CONSTRAINT activity_definitions_pkey PRIMARY KEY (id);


--
-- Name: activity_events activity_events_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_events
    ADD CONSTRAINT activity_events_pkey PRIMARY KEY (id);


--
-- Name: activity_segments activity_segments_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_segments
    ADD CONSTRAINT activity_segments_pkey PRIMARY KEY (id);


--
-- Name: activity_sessions activity_sessions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_sessions
    ADD CONSTRAINT activity_sessions_pkey PRIMARY KEY (id);


--
-- Name: activity_suggestions activity_suggestions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_suggestions
    ADD CONSTRAINT activity_suggestions_pkey PRIMARY KEY (id);


--
-- Name: courses courses_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.courses
    ADD CONSTRAINT courses_pkey PRIMARY KEY (id);


--
-- Name: groups groups_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.groups
    ADD CONSTRAINT groups_pkey PRIMARY KEY (id);


--
-- Name: health_data_deletions health_data_deletions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.health_data_deletions
    ADD CONSTRAINT health_data_deletions_pkey PRIMARY KEY (teacher_id, source, data_type, source_record_id);


--
-- Name: health_data_records health_data_records_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.health_data_records
    ADD CONSTRAINT health_data_records_pkey PRIMARY KEY (id);


--
-- Name: heart_rate_samples heart_rate_samples_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.heart_rate_samples
    ADD CONSTRAINT heart_rate_samples_pkey PRIMARY KEY (health_data_record_id, sample_index);


--
-- Name: pedagogical_models pedagogical_models_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.pedagogical_models
    ADD CONSTRAINT pedagogical_models_pkey PRIMARY KEY (id);


--
-- Name: step_records step_records_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.step_records
    ADD CONSTRAINT step_records_pkey PRIMARY KEY (health_data_record_id);


--
-- Name: teacher_onboarding teacher_onboarding_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.teacher_onboarding
    ADD CONSTRAINT teacher_onboarding_pkey PRIMARY KEY (teacher_id);


--
-- Name: teaching_contexts teaching_contexts_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.teaching_contexts
    ADD CONSTRAINT teaching_contexts_pkey PRIMARY KEY (id);


--
-- Name: telemetry_classification_rules telemetry_classification_rules_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.telemetry_classification_rules
    ADD CONSTRAINT telemetry_classification_rules_pkey PRIMARY KEY (id);


--
-- Name: telemetry_classifications telemetry_classifications_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.telemetry_classifications
    ADD CONSTRAINT telemetry_classifications_pkey PRIMARY KEY (id);


--
-- Name: telemetry_definitions telemetry_definitions_code_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.telemetry_definitions
    ADD CONSTRAINT telemetry_definitions_code_key UNIQUE (code);


--
-- Name: telemetry_definitions telemetry_definitions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.telemetry_definitions
    ADD CONSTRAINT telemetry_definitions_pkey PRIMARY KEY (id);


--
-- Name: telemetry_sessions telemetry_sessions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.telemetry_sessions
    ADD CONSTRAINT telemetry_sessions_pkey PRIMARY KEY (id);


--
-- Name: telemetry_timeline_entries telemetry_timeline_entries_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.telemetry_timeline_entries
    ADD CONSTRAINT telemetry_timeline_entries_pkey PRIMARY KEY (id);


--
-- Name: activity_availabilities uq_activity_availabilities_activity_period_group; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_availabilities
    ADD CONSTRAINT uq_activity_availabilities_activity_period_group UNIQUE (activity_id, academic_period_id, group_id);


--
-- Name: activity_catalog_entries uq_activity_catalog_entries_activity; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_catalog_entries
    ADD CONSTRAINT uq_activity_catalog_entries_activity UNIQUE (activity_id);


--
-- Name: activity_categories uq_activity_categories_id_model; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_categories
    ADD CONSTRAINT uq_activity_categories_id_model UNIQUE (id, model_id);


--
-- Name: activity_categories uq_activity_categories_model_sort; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_categories
    ADD CONSTRAINT uq_activity_categories_model_sort UNIQUE (model_id, sort_order);


--
-- Name: health_data_records uq_health_data_records_source_origin; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.health_data_records
    ADD CONSTRAINT uq_health_data_records_source_origin UNIQUE (teacher_id, source, data_type, source_record_id);


--
-- Name: teaching_contexts uq_teaching_contexts_teacher_period_group; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.teaching_contexts
    ADD CONSTRAINT uq_teaching_contexts_teacher_period_group UNIQUE (teacher_id, academic_period_id, group_id);


--
-- Name: idx_academic_period_types_active; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_academic_period_types_active ON public.academic_period_types USING btree (active);


--
-- Name: idx_academic_periods_active_dates; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_academic_periods_active_dates ON public.academic_periods USING btree (active, start_date, end_date);


--
-- Name: idx_academic_periods_type; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_academic_periods_type ON public.academic_periods USING btree (academic_period_type_id);


--
-- Name: idx_activity_availabilities_active; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_availabilities_active ON public.activity_availabilities USING btree (active);


--
-- Name: idx_activity_availabilities_activity; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_availabilities_activity ON public.activity_availabilities USING btree (activity_id);


--
-- Name: idx_activity_availabilities_group; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_availabilities_group ON public.activity_availabilities USING btree (group_id);


--
-- Name: idx_activity_availabilities_period; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_availabilities_period ON public.activity_availabilities USING btree (academic_period_id);


--
-- Name: idx_activity_catalog_entries_active; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_catalog_entries_active ON public.activity_catalog_entries USING btree (active);


--
-- Name: idx_activity_catalog_entries_category; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_catalog_entries_category ON public.activity_catalog_entries USING btree (category_id);


--
-- Name: idx_activity_catalog_entries_model; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_catalog_entries_model ON public.activity_catalog_entries USING btree (model_id);


--
-- Name: idx_activity_categories_active; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_categories_active ON public.activity_categories USING btree (active);


--
-- Name: idx_activity_categories_model; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_categories_model ON public.activity_categories USING btree (model_id);


--
-- Name: idx_activity_events_device_sequence; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX idx_activity_events_device_sequence ON public.activity_events USING btree (device_id, sequence_number);


--
-- Name: idx_activity_events_occurred_at; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_events_occurred_at ON public.activity_events USING btree (occurred_at);


--
-- Name: idx_activity_events_session; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_events_session ON public.activity_events USING btree (session_id);


--
-- Name: idx_activity_segments_activity; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_segments_activity ON public.activity_segments USING btree (activity_definition_id);


--
-- Name: idx_activity_segments_session; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_segments_session ON public.activity_segments USING btree (session_id);


--
-- Name: idx_activity_segments_started_at; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_segments_started_at ON public.activity_segments USING btree (started_at);


--
-- Name: idx_activity_session_teacher; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_session_teacher ON public.activity_sessions USING btree (teacher_id);


--
-- Name: idx_activity_sessions_started_at; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_sessions_started_at ON public.activity_sessions USING btree (started_at);


--
-- Name: idx_activity_sessions_state; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_sessions_state ON public.activity_sessions USING btree (state);


--
-- Name: idx_activity_sessions_teacher_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_sessions_teacher_id ON public.activity_sessions USING btree (teacher_id);


--
-- Name: idx_activity_sessions_teaching_context; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_sessions_teaching_context ON public.activity_sessions USING btree (teaching_context_id);


--
-- Name: idx_activity_sessions_updated_at; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_sessions_updated_at ON public.activity_sessions USING btree (updated_at);


--
-- Name: idx_activity_suggestions_category; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_suggestions_category ON public.activity_suggestions USING btree (category_id);


--
-- Name: idx_activity_suggestions_status; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_suggestions_status ON public.activity_suggestions USING btree (status);


--
-- Name: idx_activity_suggestions_teacher_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_suggestions_teacher_id ON public.activity_suggestions USING btree (teacher_id);


--
-- Name: idx_activity_suggestions_teaching_context; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_activity_suggestions_teaching_context ON public.activity_suggestions USING btree (teaching_context_id);


--
-- Name: idx_classification_category; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_classification_category ON public.telemetry_classifications USING btree (category);


--
-- Name: idx_courses_active; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_courses_active ON public.courses USING btree (active);


--
-- Name: idx_groups_active; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_groups_active ON public.groups USING btree (active);


--
-- Name: idx_groups_course; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_groups_course ON public.groups USING btree (course_id);


--
-- Name: idx_health_data_records_source_data_origin; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_health_data_records_source_data_origin ON public.health_data_records USING btree (teacher_id, source, data_type, data_origin);


--
-- Name: idx_health_data_records_teacher_source_type_occurred; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_health_data_records_teacher_source_type_occurred ON public.health_data_records USING btree (teacher_id, source, data_type, start_at, source_record_id);


--
-- Name: idx_health_data_records_teacher_source_type_recorded; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_health_data_records_teacher_source_type_recorded ON public.health_data_records USING btree (teacher_id, source, data_type, recorded_at, source_record_id);


--
-- Name: idx_heart_rate_samples_occurred; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_heart_rate_samples_occurred ON public.heart_rate_samples USING btree (health_data_record_id, occurred_at);


--
-- Name: idx_pedagogical_models_active; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_pedagogical_models_active ON public.pedagogical_models USING btree (active);


--
-- Name: idx_teaching_contexts_active; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_teaching_contexts_active ON public.teaching_contexts USING btree (active);


--
-- Name: idx_teaching_contexts_group; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_teaching_contexts_group ON public.teaching_contexts USING btree (group_id);


--
-- Name: idx_teaching_contexts_period; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_teaching_contexts_period ON public.teaching_contexts USING btree (academic_period_id);


--
-- Name: idx_teaching_contexts_teacher; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_teaching_contexts_teacher ON public.teaching_contexts USING btree (teacher_id);


--
-- Name: idx_telemetry_sessions_definition; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_telemetry_sessions_definition ON public.telemetry_sessions USING btree (telemetry_definition_id);


--
-- Name: idx_telemetry_sessions_started_at; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_telemetry_sessions_started_at ON public.telemetry_sessions USING btree (started_at);


--
-- Name: idx_telemetry_sessions_status; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_telemetry_sessions_status ON public.telemetry_sessions USING btree (status);


--
-- Name: idx_telemetry_sessions_teacher; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_telemetry_sessions_teacher ON public.telemetry_sessions USING btree (teacher_id);


--
-- Name: idx_telemetry_sessions_updated_at; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_telemetry_sessions_updated_at ON public.telemetry_sessions USING btree (updated_at);


--
-- Name: idx_telemetry_timeline_application; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_telemetry_timeline_application ON public.telemetry_timeline_entries USING btree (application_name);


--
-- Name: idx_telemetry_timeline_domain; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_telemetry_timeline_domain ON public.telemetry_timeline_entries USING btree (domain);


--
-- Name: idx_telemetry_timeline_event_type; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_telemetry_timeline_event_type ON public.telemetry_timeline_entries USING btree (event_type);


--
-- Name: idx_telemetry_timeline_occurred_at; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_telemetry_timeline_occurred_at ON public.telemetry_timeline_entries USING btree (occurred_at);


--
-- Name: idx_telemetry_timeline_session; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_telemetry_timeline_session ON public.telemetry_timeline_entries USING btree (telemetry_session_id);


--
-- Name: uq_academic_period_types_code_ci; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX uq_academic_period_types_code_ci ON public.academic_period_types USING btree (lower((code)::text));


--
-- Name: uq_academic_period_types_name_ci; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX uq_academic_period_types_name_ci ON public.academic_period_types USING btree (lower((name)::text));


--
-- Name: uq_academic_periods_code_ci; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX uq_academic_periods_code_ci ON public.academic_periods USING btree (lower((code)::text));


--
-- Name: uq_activity_categories_model_code_ci; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX uq_activity_categories_model_code_ci ON public.activity_categories USING btree (model_id, lower((code)::text));


--
-- Name: uq_activity_session_id_version; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX uq_activity_session_id_version ON public.activity_sessions USING btree (id, version);


--
-- Name: uq_courses_code_ci; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX uq_courses_code_ci ON public.courses USING btree (lower((code)::text));


--
-- Name: uq_groups_course_code_ci; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX uq_groups_course_code_ci ON public.groups USING btree (course_id, lower((code)::text));


--
-- Name: uq_pedagogical_models_code_ci; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX uq_pedagogical_models_code_ci ON public.pedagogical_models USING btree (lower((code)::text));


--
-- Name: uq_telemetry_session_version; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX uq_telemetry_session_version ON public.telemetry_sessions USING btree (id, version);


--
-- Name: academic_periods fk_academic_periods_type; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.academic_periods
    ADD CONSTRAINT fk_academic_periods_type FOREIGN KEY (academic_period_type_id) REFERENCES public.academic_period_types(id);


--
-- Name: activity_availabilities fk_activity_availabilities_activity; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_availabilities
    ADD CONSTRAINT fk_activity_availabilities_activity FOREIGN KEY (activity_id) REFERENCES public.activity_definitions(id);


--
-- Name: activity_availabilities fk_activity_availabilities_group; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_availabilities
    ADD CONSTRAINT fk_activity_availabilities_group FOREIGN KEY (group_id) REFERENCES public.groups(id);


--
-- Name: activity_availabilities fk_activity_availabilities_period; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_availabilities
    ADD CONSTRAINT fk_activity_availabilities_period FOREIGN KEY (academic_period_id) REFERENCES public.academic_periods(id);


--
-- Name: activity_catalog_entries fk_activity_catalog_entries_activity; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_catalog_entries
    ADD CONSTRAINT fk_activity_catalog_entries_activity FOREIGN KEY (activity_id) REFERENCES public.activity_definitions(id);


--
-- Name: activity_catalog_entries fk_activity_catalog_entries_category_model; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_catalog_entries
    ADD CONSTRAINT fk_activity_catalog_entries_category_model FOREIGN KEY (category_id, model_id) REFERENCES public.activity_categories(id, model_id);


--
-- Name: activity_catalog_entries fk_activity_catalog_entries_model; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_catalog_entries
    ADD CONSTRAINT fk_activity_catalog_entries_model FOREIGN KEY (model_id) REFERENCES public.pedagogical_models(id);


--
-- Name: activity_categories fk_activity_categories_model; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_categories
    ADD CONSTRAINT fk_activity_categories_model FOREIGN KEY (model_id) REFERENCES public.pedagogical_models(id);


--
-- Name: activity_events fk_activity_events_session; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_events
    ADD CONSTRAINT fk_activity_events_session FOREIGN KEY (session_id) REFERENCES public.activity_sessions(id) ON DELETE CASCADE;


--
-- Name: activity_segments fk_activity_segments_activity_definition; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_segments
    ADD CONSTRAINT fk_activity_segments_activity_definition FOREIGN KEY (activity_definition_id) REFERENCES public.activity_definitions(id);


--
-- Name: activity_segments fk_activity_segments_session; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_segments
    ADD CONSTRAINT fk_activity_segments_session FOREIGN KEY (session_id) REFERENCES public.activity_sessions(id) ON DELETE CASCADE;


--
-- Name: activity_sessions fk_activity_sessions_teaching_context; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_sessions
    ADD CONSTRAINT fk_activity_sessions_teaching_context FOREIGN KEY (teaching_context_id) REFERENCES public.teaching_contexts(id);


--
-- Name: activity_suggestions fk_activity_suggestions_activity_definition; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_suggestions
    ADD CONSTRAINT fk_activity_suggestions_activity_definition FOREIGN KEY (created_activity_definition_id) REFERENCES public.activity_definitions(id);


--
-- Name: activity_suggestions fk_activity_suggestions_category; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_suggestions
    ADD CONSTRAINT fk_activity_suggestions_category FOREIGN KEY (category_id) REFERENCES public.activity_categories(id);


--
-- Name: activity_suggestions fk_activity_suggestions_teaching_context; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.activity_suggestions
    ADD CONSTRAINT fk_activity_suggestions_teaching_context FOREIGN KEY (teaching_context_id) REFERENCES public.teaching_contexts(id);


--
-- Name: groups fk_groups_course; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.groups
    ADD CONSTRAINT fk_groups_course FOREIGN KEY (course_id) REFERENCES public.courses(id);


--
-- Name: teaching_contexts fk_teaching_contexts_group; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.teaching_contexts
    ADD CONSTRAINT fk_teaching_contexts_group FOREIGN KEY (group_id) REFERENCES public.groups(id);


--
-- Name: teaching_contexts fk_teaching_contexts_period; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.teaching_contexts
    ADD CONSTRAINT fk_teaching_contexts_period FOREIGN KEY (academic_period_id) REFERENCES public.academic_periods(id);


--
-- Name: telemetry_classifications fk_telemetry_classification_entry; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.telemetry_classifications
    ADD CONSTRAINT fk_telemetry_classification_entry FOREIGN KEY (telemetry_timeline_entry_id) REFERENCES public.telemetry_timeline_entries(id) ON DELETE CASCADE;


--
-- Name: telemetry_sessions fk_telemetry_session_definition; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.telemetry_sessions
    ADD CONSTRAINT fk_telemetry_session_definition FOREIGN KEY (telemetry_definition_id) REFERENCES public.telemetry_definitions(id);


--
-- Name: telemetry_timeline_entries fk_telemetry_timeline_session; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.telemetry_timeline_entries
    ADD CONSTRAINT fk_telemetry_timeline_session FOREIGN KEY (telemetry_session_id) REFERENCES public.telemetry_sessions(id) ON DELETE CASCADE;


--
-- Name: heart_rate_samples heart_rate_samples_health_data_record_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.heart_rate_samples
    ADD CONSTRAINT heart_rate_samples_health_data_record_id_fkey FOREIGN KEY (health_data_record_id) REFERENCES public.health_data_records(id) ON DELETE CASCADE;


--
-- Name: step_records step_records_health_data_record_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.step_records
    ADD CONSTRAINT step_records_health_data_record_id_fkey FOREIGN KEY (health_data_record_id) REFERENCES public.health_data_records(id) ON DELETE CASCADE;


--
-- PostgreSQL database dump complete
--

