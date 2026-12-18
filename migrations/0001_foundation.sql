CREATE EXTENSION IF NOT EXISTS pg_trgm;
CREATE EXTENSION IF NOT EXISTS btree_gist;

CREATE TABLE municipalities (
    id                    UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code                  TEXT NOT NULL UNIQUE CHECK (code ~ '^[A-Z0-9-]{2,20}$'),
    name                  TEXT NOT NULL,
    region                TEXT NOT NULL DEFAULT '',
    timezone              TEXT NOT NULL DEFAULT 'UTC',
    contact_email         TEXT NOT NULL,
    active                BOOLEAN NOT NULL DEFAULT TRUE,
    duplicate_radius_m    INTEGER NOT NULL DEFAULT 150 CHECK (duplicate_radius_m BETWEEN 10 AND 5000),
    duplicate_window_days INTEGER NOT NULL DEFAULT 30 CHECK (duplicate_window_days BETWEEN 1 AND 365),
    auto_escalation       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE departments (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id UUID NOT NULL REFERENCES municipalities(id),
    code            TEXT NOT NULL,
    name            TEXT NOT NULL,
    description     TEXT NOT NULL DEFAULT '',
    active          BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (municipality_id, code),
    UNIQUE (id, municipality_id)
);

CREATE TABLE users (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id UUID REFERENCES municipalities(id),
    department_id   UUID,
    email           TEXT NOT NULL,
    password_hash   TEXT NOT NULL,
    full_name       TEXT NOT NULL,
    phone           TEXT,
    address         TEXT,
    role            TEXT NOT NULL CHECK (role IN ('platform_admin','municipal_admin','department_manager',
                        'dispatcher','field_worker','inspector','citizen','auditor')),
    status          TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active','suspended','deactivated')),
    token_version   INTEGER NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK ((role = 'platform_admin') = (municipality_id IS NULL)),
    CHECK (role NOT IN ('department_manager','field_worker') OR department_id IS NOT NULL),
    CHECK (role IN ('department_manager','field_worker','dispatcher') OR department_id IS NULL),
    FOREIGN KEY (department_id, municipality_id) REFERENCES departments(id, municipality_id),
    UNIQUE (id, municipality_id)
);
CREATE UNIQUE INDEX users_email_unique ON users (lower(email));
CREATE INDEX users_municipality_role ON users (municipality_id, role);

CREATE TABLE service_categories (
    id                   UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id      UUID NOT NULL REFERENCES municipalities(id),
    department_id        UUID NOT NULL,
    code                 TEXT NOT NULL,
    name                 TEXT NOT NULL,
    default_priority     TEXT NOT NULL DEFAULT 'medium' CHECK (default_priority IN ('low','medium','high','urgent')),
    sla_response_hours   INTEGER NOT NULL CHECK (sla_response_hours > 0),
    sla_resolution_hours INTEGER NOT NULL CHECK (sla_resolution_hours >= sla_response_hours),
    active               BOOLEAN NOT NULL DEFAULT TRUE,
    UNIQUE (municipality_id, code),
    UNIQUE (id, municipality_id),
    FOREIGN KEY (department_id, municipality_id) REFERENCES departments(id, municipality_id)
);

CREATE TABLE coverage_areas (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id UUID NOT NULL,
    department_id   UUID NOT NULL,
    name            TEXT NOT NULL,
    min_lat         DOUBLE PRECISION NOT NULL CHECK (min_lat BETWEEN -90 AND 90),
    max_lat         DOUBLE PRECISION NOT NULL CHECK (max_lat BETWEEN -90 AND 90),
    min_lng         DOUBLE PRECISION NOT NULL CHECK (min_lng BETWEEN -180 AND 180),
    max_lng         DOUBLE PRECISION NOT NULL CHECK (max_lng BETWEEN -180 AND 180),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (min_lat < max_lat AND min_lng < max_lng),
    FOREIGN KEY (department_id, municipality_id) REFERENCES departments(id, municipality_id)
);
