CREATE TABLE equipment (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id UUID NOT NULL,
    department_id   UUID NOT NULL,
    asset_tag       TEXT NOT NULL,
    name            TEXT NOT NULL,
    kind            TEXT NOT NULL,
    status          TEXT NOT NULL DEFAULT 'available' CHECK (status IN ('available','maintenance','retired')),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (municipality_id, asset_tag),
    UNIQUE (id, municipality_id),
    FOREIGN KEY (department_id, municipality_id) REFERENCES departments(id, municipality_id)
);

CREATE TABLE equipment_bookings (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id UUID NOT NULL,
    equipment_id    UUID NOT NULL,
    work_order_id   UUID NOT NULL,
    period          TSTZRANGE NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (equipment_id, municipality_id) REFERENCES equipment(id, municipality_id),
    FOREIGN KEY (work_order_id, municipality_id) REFERENCES work_orders(id, municipality_id) ON DELETE CASCADE,
    CONSTRAINT equipment_no_overlap EXCLUDE USING gist (equipment_id WITH =, period WITH &&)
);

CREATE TABLE equipment_maintenance (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    equipment_id UUID NOT NULL REFERENCES equipment(id) ON DELETE CASCADE,
    performed_on DATE NOT NULL,
    description  TEXT NOT NULL,
    cost_cents   BIGINT NOT NULL DEFAULT 0 CHECK (cost_cents >= 0),
    recorded_by  UUID NOT NULL REFERENCES users(id),
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE materials (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id UUID NOT NULL REFERENCES municipalities(id),
    sku             TEXT NOT NULL,
    name            TEXT NOT NULL,
    unit            TEXT NOT NULL,
    unit_cost_cents BIGINT NOT NULL CHECK (unit_cost_cents >= 0),
    stock_quantity  BIGINT NOT NULL DEFAULT 0 CHECK (stock_quantity >= 0),
    UNIQUE (municipality_id, sku),
    UNIQUE (id, municipality_id)
);

CREATE TABLE material_requirements (
    work_order_id      UUID NOT NULL REFERENCES work_orders(id) ON DELETE CASCADE,
    material_id        UUID NOT NULL REFERENCES materials(id),
    estimated_quantity BIGINT NOT NULL CHECK (estimated_quantity > 0),
    unit_cost_cents    BIGINT NOT NULL CHECK (unit_cost_cents >= 0),
    PRIMARY KEY (work_order_id, material_id)
);

CREATE TABLE material_usage (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    work_order_id   UUID NOT NULL REFERENCES work_orders(id),
    material_id     UUID NOT NULL REFERENCES materials(id),
    quantity        BIGINT NOT NULL CHECK (quantity > 0),
    unit_cost_cents BIGINT NOT NULL CHECK (unit_cost_cents >= 0),
    recorded_by     UUID NOT NULL REFERENCES users(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX material_usage_work_order ON material_usage (work_order_id);

CREATE TABLE inspections (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id UUID NOT NULL,
    work_order_id   UUID NOT NULL,
    inspector_id    UUID NOT NULL,
    scheduled_at    TIMESTAMPTZ NOT NULL,
    status          TEXT NOT NULL DEFAULT 'scheduled' CHECK (status IN ('scheduled','passed','failed','cancelled')),
    summary         TEXT,
    completed_at    TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (work_order_id, municipality_id) REFERENCES work_orders(id, municipality_id) ON DELETE CASCADE,
    FOREIGN KEY (inspector_id, municipality_id) REFERENCES users(id, municipality_id)
);
CREATE UNIQUE INDEX one_open_inspection ON inspections (work_order_id) WHERE status = 'scheduled';
CREATE INDEX inspections_inspector ON inspections (inspector_id, status);

CREATE TABLE inspection_items (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    inspection_id UUID NOT NULL REFERENCES inspections(id) ON DELETE CASCADE,
    position      INTEGER NOT NULL,
    label         TEXT NOT NULL,
    required      BOOLEAN NOT NULL DEFAULT TRUE,
    result        TEXT NOT NULL DEFAULT 'pending' CHECK (result IN ('pending','pass','fail','not_applicable')),
    note          TEXT
);

CREATE TABLE defects (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    inspection_id UUID NOT NULL REFERENCES inspections(id) ON DELETE CASCADE,
    work_order_id UUID NOT NULL REFERENCES work_orders(id) ON DELETE CASCADE,
    description   TEXT NOT NULL,
    severity      TEXT NOT NULL CHECK (severity IN ('minor','moderate','major','critical')),
    status        TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open','resolved')),
    resolved_at   TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE budgets (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id UUID NOT NULL,
    department_id   UUID NOT NULL,
    fiscal_year     INTEGER NOT NULL CHECK (fiscal_year BETWEEN 2000 AND 2100),
    allocated_cents BIGINT NOT NULL CHECK (allocated_cents >= 0),
    UNIQUE (department_id, fiscal_year),
    FOREIGN KEY (department_id, municipality_id) REFERENCES departments(id, municipality_id)
);

CREATE TABLE expenditures (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id UUID NOT NULL,
    department_id   UUID NOT NULL,
    work_order_id   UUID REFERENCES work_orders(id),
    category        TEXT NOT NULL CHECK (category IN ('material','labor','equipment','contractor','other')),
    amount_cents    BIGINT NOT NULL CHECK (amount_cents >= 0),
    description     TEXT NOT NULL,
    incurred_on     DATE NOT NULL DEFAULT CURRENT_DATE,
    recorded_by     UUID NOT NULL REFERENCES users(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (department_id, municipality_id) REFERENCES departments(id, municipality_id)
);
CREATE INDEX expenditures_department ON expenditures (department_id, incurred_on);
CREATE INDEX expenditures_work_order ON expenditures (work_order_id);

CREATE TABLE notifications (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind       TEXT NOT NULL,
    title      TEXT NOT NULL,
    body       TEXT NOT NULL,
    request_id UUID REFERENCES service_requests(id) ON DELETE CASCADE,
    read_at    TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX notifications_user ON notifications (user_id, created_at DESC);

CREATE TABLE department_updates (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    municipality_id UUID NOT NULL,
    department_id   UUID NOT NULL,
    title           TEXT NOT NULL,
    body            TEXT NOT NULL,
    published_by    UUID NOT NULL REFERENCES users(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (department_id, municipality_id) REFERENCES departments(id, municipality_id)
);

CREATE TABLE audit_logs (
    id              BIGSERIAL PRIMARY KEY,
    municipality_id UUID REFERENCES municipalities(id),
    actor_id        UUID REFERENCES users(id),
    action          TEXT NOT NULL,
    entity_type     TEXT NOT NULL,
    entity_id       UUID,
    details         JSONB NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX audit_tenant ON audit_logs (municipality_id, id DESC);
CREATE INDEX audit_entity ON audit_logs (entity_type, entity_id);

CREATE FUNCTION reject_audit_mutation() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'audit_logs is append-only';
END $$;
CREATE TRIGGER audit_append_only BEFORE UPDATE OR DELETE ON audit_logs
    FOR EACH ROW EXECUTE FUNCTION reject_audit_mutation();
