CREATE SEQUENCE work_order_reference_seq;

CREATE TABLE work_orders (
    id                   UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id      UUID NOT NULL REFERENCES municipalities(id),
    department_id        UUID NOT NULL,
    reference            TEXT NOT NULL UNIQUE DEFAULT 'WO-' || lpad(nextval('work_order_reference_seq')::text, 7, '0'),
    title                TEXT NOT NULL,
    scope                TEXT NOT NULL,
    priority             TEXT NOT NULL CHECK (priority IN ('low','medium','high','urgent')),
    status               TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft','scheduled','in_progress','on_hold',
                             'pending_inspection','rework','completed','cancelled')),
    estimated_cost_cents BIGINT NOT NULL DEFAULT 0 CHECK (estimated_cost_cents >= 0),
    requires_inspection  BOOLEAN NOT NULL DEFAULT TRUE,
    planned_start        TIMESTAMPTZ,
    planned_end          TIMESTAMPTZ,
    started_at           TIMESTAMPTZ,
    submitted_at         TIMESTAMPTZ,
    completed_at         TIMESTAMPTZ,
    completion_notes     TEXT,
    approved_by          UUID REFERENCES users(id),
    version              INTEGER NOT NULL DEFAULT 1,
    created_by           UUID NOT NULL REFERENCES users(id),
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (planned_end IS NULL OR planned_start IS NULL OR planned_end > planned_start),
    UNIQUE (id, municipality_id),
    FOREIGN KEY (department_id, municipality_id) REFERENCES departments(id, municipality_id)
);
CREATE INDEX work_orders_tenant ON work_orders (municipality_id, department_id, status);

-- A request belongs to at most one work order; cancelling a work order removes its links.
CREATE TABLE work_order_requests (
    work_order_id   UUID NOT NULL,
    request_id      UUID NOT NULL UNIQUE,
    municipality_id UUID NOT NULL,
    PRIMARY KEY (work_order_id, request_id),
    FOREIGN KEY (work_order_id, municipality_id) REFERENCES work_orders(id, municipality_id) ON DELETE CASCADE,
    FOREIGN KEY (request_id, municipality_id) REFERENCES service_requests(id, municipality_id) ON DELETE CASCADE
);

CREATE TABLE work_order_tasks (
    id               UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    work_order_id    UUID NOT NULL REFERENCES work_orders(id) ON DELETE CASCADE,
    title            TEXT NOT NULL,
    description      TEXT NOT NULL DEFAULT '',
    status           TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','in_progress','done','skipped')),
    assigned_user_id UUID REFERENCES users(id),
    progress_percent INTEGER NOT NULL DEFAULT 0 CHECK (progress_percent BETWEEN 0 AND 100),
    estimated_minutes INTEGER NOT NULL DEFAULT 0 CHECK (estimated_minutes >= 0),
    actual_minutes   INTEGER NOT NULL DEFAULT 0 CHECK (actual_minutes >= 0),
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX tasks_work_order ON work_order_tasks (work_order_id);
CREATE INDEX tasks_assignee ON work_order_tasks (assigned_user_id);

CREATE TABLE progress_updates (
    id            BIGSERIAL PRIMARY KEY,
    work_order_id UUID NOT NULL REFERENCES work_orders(id) ON DELETE CASCADE,
    task_id       UUID REFERENCES work_order_tasks(id) ON DELETE CASCADE,
    author_id     UUID NOT NULL REFERENCES users(id),
    note          TEXT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX progress_work_order ON progress_updates (work_order_id, id);

CREATE TABLE staff_profiles (
    user_id               UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    job_title             TEXT NOT NULL DEFAULT '',
    hourly_rate_cents     BIGINT NOT NULL DEFAULT 0 CHECK (hourly_rate_cents >= 0),
    weekly_capacity_hours INTEGER NOT NULL DEFAULT 40 CHECK (weekly_capacity_hours BETWEEN 1 AND 84),
    skills                TEXT[] NOT NULL DEFAULT '{}'
);

CREATE TABLE staff_shifts (
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    weekday    SMALLINT NOT NULL CHECK (weekday BETWEEN 1 AND 7),
    start_time TIME NOT NULL,
    end_time   TIME NOT NULL,
    PRIMARY KEY (user_id, weekday),
    CHECK (end_time > start_time)
);

CREATE TABLE staff_time_off (
    id        UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id   UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    starts_at TIMESTAMPTZ NOT NULL,
    ends_at   TIMESTAMPTZ NOT NULL,
    reason    TEXT NOT NULL,
    CHECK (ends_at > starts_at)
);
CREATE INDEX time_off_user ON staff_time_off (user_id, starts_at);

CREATE TABLE crews (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id UUID NOT NULL,
    department_id   UUID NOT NULL,
    name            TEXT NOT NULL,
    active          BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (municipality_id, name),
    UNIQUE (id, municipality_id),
    FOREIGN KEY (department_id, municipality_id) REFERENCES departments(id, municipality_id)
);

CREATE TABLE crew_members (
    crew_id UUID NOT NULL REFERENCES crews(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id),
    is_lead BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (crew_id, user_id)
);

CREATE TABLE assignments (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id UUID NOT NULL,
    work_order_id   UUID NOT NULL,
    crew_id         UUID,
    user_id         UUID REFERENCES users(id),
    starts_at       TIMESTAMPTZ NOT NULL,
    ends_at         TIMESTAMPTZ NOT NULL,
    status          TEXT NOT NULL DEFAULT 'scheduled' CHECK (status IN ('scheduled','completed','cancelled')),
    created_by      UUID NOT NULL REFERENCES users(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (ends_at > starts_at),
    CHECK ((crew_id IS NULL) <> (user_id IS NULL)),
    FOREIGN KEY (work_order_id, municipality_id) REFERENCES work_orders(id, municipality_id) ON DELETE CASCADE,
    FOREIGN KEY (crew_id, municipality_id) REFERENCES crews(id, municipality_id)
);
CREATE INDEX assignments_work_order ON assignments (work_order_id);

-- One row per person per assignment. The exclusion constraint makes double booking
-- impossible even when two dispatchers assign at the same moment.
CREATE TABLE assignment_slots (
    assignment_id UUID NOT NULL REFERENCES assignments(id) ON DELETE CASCADE,
    user_id       UUID NOT NULL REFERENCES users(id),
    period        TSTZRANGE NOT NULL,
    PRIMARY KEY (assignment_id, user_id),
    CONSTRAINT assignment_slots_no_overlap EXCLUDE USING gist (user_id WITH =, period WITH &&)
);
