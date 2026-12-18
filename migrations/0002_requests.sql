CREATE SEQUENCE request_reference_seq;

CREATE TABLE service_requests (
    id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id    UUID NOT NULL REFERENCES municipalities(id),
    reference          TEXT NOT NULL UNIQUE DEFAULT 'SR-' || lpad(nextval('request_reference_seq')::text, 7, '0'),
    citizen_id         UUID NOT NULL,
    category_id        UUID NOT NULL,
    department_id      UUID NOT NULL,
    title              TEXT NOT NULL,
    description        TEXT NOT NULL,
    address            TEXT NOT NULL,
    latitude           DOUBLE PRECISION CHECK (latitude BETWEEN -90 AND 90),
    longitude          DOUBLE PRECISION CHECK (longitude BETWEEN -180 AND 180),
    priority           TEXT NOT NULL CHECK (priority IN ('low','medium','high','urgent')),
    severity           TEXT NOT NULL CHECK (severity IN ('minor','moderate','major','critical')),
    status             TEXT NOT NULL DEFAULT 'submitted' CHECK (status IN ('submitted','under_review',
                           'info_requested','approved','rejected','in_progress','resolved','closed','cancelled','duplicate')),
    response_due_at    TIMESTAMPTZ NOT NULL,
    resolution_due_at  TIMESTAMPTZ NOT NULL,
    first_responded_at TIMESTAMPTZ,
    resolved_at        TIMESTAMPTZ,
    escalation_level   INTEGER NOT NULL DEFAULT 0 CHECK (escalation_level BETWEEN 0 AND 2),
    escalated_at       TIMESTAMPTZ,
    version            INTEGER NOT NULL DEFAULT 1,
    idempotency_key    TEXT,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK ((latitude IS NULL) = (longitude IS NULL)),
    UNIQUE (id, municipality_id),
    FOREIGN KEY (citizen_id, municipality_id) REFERENCES users(id, municipality_id),
    FOREIGN KEY (category_id, municipality_id) REFERENCES service_categories(id, municipality_id),
    FOREIGN KEY (department_id, municipality_id) REFERENCES departments(id, municipality_id)
);
CREATE UNIQUE INDEX requests_idempotency ON service_requests (citizen_id, idempotency_key) WHERE idempotency_key IS NOT NULL;
CREATE INDEX requests_tenant_status ON service_requests (municipality_id, status, created_at DESC);
CREATE INDEX requests_department ON service_requests (department_id, status);
CREATE INDEX requests_citizen ON service_requests (citizen_id, created_at DESC);
CREATE INDEX requests_due ON service_requests (resolution_due_at) WHERE status NOT IN ('resolved','closed','rejected','cancelled','duplicate');
CREATE INDEX requests_geo ON service_requests (municipality_id, latitude, longitude) WHERE latitude IS NOT NULL;
CREATE INDEX requests_text ON service_requests USING gin ((title || ' ' || description) gin_trgm_ops);

CREATE TABLE request_status_history (
    id          BIGSERIAL PRIMARY KEY,
    request_id  UUID NOT NULL REFERENCES service_requests(id) ON DELETE CASCADE,
    from_status TEXT,
    to_status   TEXT NOT NULL,
    changed_by  UUID REFERENCES users(id),
    note        TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX history_request ON request_status_history (request_id, id);

CREATE TABLE request_comments (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    request_id UUID NOT NULL REFERENCES service_requests(id) ON DELETE CASCADE,
    author_id  UUID NOT NULL REFERENCES users(id),
    body       TEXT NOT NULL,
    internal   BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX comments_request ON request_comments (request_id, created_at);

CREATE TABLE request_attachments (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    request_id   UUID NOT NULL REFERENCES service_requests(id) ON DELETE CASCADE,
    uploaded_by  UUID NOT NULL REFERENCES users(id),
    file_name    TEXT NOT NULL,
    content_type TEXT NOT NULL,
    size_bytes   BIGINT NOT NULL CHECK (size_bytes > 0),
    storage_key  TEXT NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX attachments_request ON request_attachments (request_id);

CREATE TABLE request_links (
    request_id         UUID NOT NULL REFERENCES service_requests(id) ON DELETE CASCADE,
    related_request_id UUID NOT NULL REFERENCES service_requests(id) ON DELETE CASCADE,
    link_type          TEXT NOT NULL CHECK (link_type IN ('duplicate','related')),
    created_by         UUID REFERENCES users(id),
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (request_id, related_request_id),
    CHECK (request_id <> related_request_id)
);

CREATE TABLE request_feedback (
    request_id UUID PRIMARY KEY REFERENCES service_requests(id) ON DELETE CASCADE,
    citizen_id UUID NOT NULL REFERENCES users(id),
    rating     INTEGER NOT NULL CHECK (rating BETWEEN 1 AND 5),
    comment    TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
