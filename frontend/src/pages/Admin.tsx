import { useState } from 'react';
import { api } from '../api/client';
import type { Category, CoverageArea, Department, Municipality, User } from '../api/types';
import { useCan, useSession } from '../auth/store';
import { ActionForm } from '../components/ActionForm';
import { Badge, Card, Load, Page, PagedTable, Reveal, Select, Table } from '../components/ui';
import { label } from '../lib/format';
import { useDepartments } from '../lib/names';
import { useApi } from '../lib/useApi';

export function Admin() {
  const can = useCan();
  const tenant = useSession((s) => s.user?.role !== 'platform_admin' || s.municipalityId !== null);
  return (
    <Page title="Administration">
      {can('manage_municipalities') && <Municipalities />}
      {tenant && (
        <>
          {can('manage_admin_settings') && <Profile />}
          {can('manage_departments') && <Structure />}
          {can('manage_users') && <Users />}
        </>
      )}
    </Page>
  );
}

function Municipalities() {
  const list = useApi<Municipality[]>('/municipalities');
  return (
    <Card title="Municipalities">
      <Load of={list}>
        {(rows) => (
          <Table<Municipality>
            rows={rows}
            rowKey={(m) => m.id}
            columns={[
              { head: 'Code', cell: (m) => m.code },
              { head: 'Name', cell: (m) => m.name },
              { head: 'Region', cell: (m) => m.region },
              { head: 'Time zone', cell: (m) => m.timezone },
            ]}
          />
        )}
      </Load>
      <Reveal title="New municipality">
        <ActionForm
          submit="Create municipality"
          success="Created. Reload the page to see it in the selector."
          onDone={list.reload}
          fields={[
            { name: 'code', label: 'Code', required: true },
            { name: 'name', label: 'Name', required: true },
            { name: 'region', label: 'Region' },
            { name: 'timezone', label: 'Time zone', value: 'UTC', help: 'IANA name, such as Asia/Karachi.' },
            { name: 'contact_email', label: 'Contact email', type: 'email', required: true },
          ]}
          onSubmit={(v) => api.post('/municipalities', v)}
        />
      </Reveal>
    </Card>
  );
}

function Profile() {
  const municipality = useApi<Municipality>('/municipality');
  return (
    <Card title="Municipality profile">
      <Load of={municipality}>
        {(m) => (
          <>
            <p className="muted">{m.code} · {m.region} · {m.timezone}</p>
            <ActionForm
              submit="Save settings"
              keep
              onDone={municipality.reload}
              fields={[
                { name: 'name', label: 'Name', value: m.name, required: true },
                { name: 'contact_email', label: 'Contact email', type: 'email', value: m.contact_email, required: true },
                { name: 'duplicate_radius_m', label: 'Duplicate search radius (m)', type: 'number', value: m.duplicate_radius_m, min: 10, max: 5000 },
                { name: 'duplicate_window_days', label: 'Duplicate search window (days)', type: 'number', value: m.duplicate_window_days, min: 1, max: 365 },
                { name: 'auto_escalation', label: 'Escalate overdue requests automatically', type: 'checkbox', value: m.auto_escalation },
              ]}
              onSubmit={(v) => api.patch('/municipality', v)}
            />
          </>
        )}
      </Load>
      <Reveal title="Escalate overdue requests now">
        <ActionForm submit="Run escalation" success="Escalation run finished." onSubmit={() => api.post('/requests/escalate-overdue')} />
      </Reveal>
    </Card>
  );
}

function Structure() {
  const departments = useApi<Department[]>('/departments');
  const categories = useApi<Category[]>('/categories');
  const areas = useApi<CoverageArea[]>('/coverage-areas');
  const lookup = useDepartments();
  const toggle = (path: string, active: boolean, reload: () => void) => (
    <ActionForm submit={active ? 'Deactivate' : 'Activate'} onDone={reload} onSubmit={() => api.patch(path, { active: !active })} />
  );
  const deptField = { name: 'department_id', label: 'Department', type: 'select' as const, required: true, options: (departments.data ?? []).map((d) => ({ value: d.id, label: d.name })) };
  return (
    <div className="grid">
      <Card title="Departments">
        <Load of={departments}>
          {(rows) => (
            <Table<Department>
              rows={rows}
              rowKey={(d) => d.id}
              columns={[
                { head: 'Code', cell: (d) => d.code },
                { head: 'Name', cell: (d) => d.name },
                { head: 'State', cell: (d) => <Badge value={d.active ? 'active' : 'inactive'} /> },
                { head: 'Action', cell: (d) => toggle(`/departments/${d.id}`, d.active, departments.reload) },
              ]}
            />
          )}
        </Load>
        <Reveal title="New department">
          <ActionForm
            submit="Create department"
            onDone={departments.reload}
            fields={[
              { name: 'code', label: 'Code', required: true },
              { name: 'name', label: 'Name', required: true },
              { name: 'description', label: 'Description' },
            ]}
            onSubmit={(v) => api.post('/departments', v)}
          />
        </Reveal>
      </Card>
      <Card title="Service categories">
        <Load of={categories}>
          {(rows) => (
            <Table<Category>
              rows={rows}
              rowKey={(c) => c.id}
              columns={[
                { head: 'Name', cell: (c) => c.name },
                { head: 'Department', cell: (c) => lookup.name(c.department_id) },
                { head: 'SLA (h)', cell: (c) => `${c.sla_response_hours} / ${c.sla_resolution_hours}` },
                { head: 'State', cell: (c) => <Badge value={c.active ? 'active' : 'inactive'} /> },
                { head: 'Action', cell: (c) => toggle(`/categories/${c.id}`, c.active, categories.reload) },
              ]}
            />
          )}
        </Load>
        <Reveal title="New category">
          <ActionForm
            submit="Create category"
            onDone={categories.reload}
            fields={[
              { name: 'code', label: 'Code', required: true },
              { name: 'name', label: 'Name', required: true },
              deptField,
              { name: 'default_priority', label: 'Default priority', type: 'select', required: true, options: ['low', 'medium', 'high', 'urgent'] },
              { name: 'sla_response_hours', label: 'Response SLA (hours)', type: 'number', required: true, min: 1, step: '1' },
              { name: 'sla_resolution_hours', label: 'Resolution SLA (hours)', type: 'number', required: true, min: 1, step: '1' },
            ]}
            onSubmit={(v) => api.post('/categories', v)}
          />
        </Reveal>
      </Card>
      <Card title="Coverage areas">
        <Load of={areas}>
          {(rows) => (
            <Table<CoverageArea>
              rows={rows}
              rowKey={(a) => a.id}
              columns={[
                { head: 'Name', cell: (a) => a.name },
                { head: 'Department', cell: (a) => lookup.name(a.department_id) },
                { head: 'Bounds', cell: (a) => `${a.min_lat.toFixed(3)} to ${a.max_lat.toFixed(3)}, ${a.min_lng.toFixed(3)} to ${a.max_lng.toFixed(3)}` },
                { head: 'Action', cell: (a) => <ActionForm submit="Delete" danger confirm={`Delete ${a.name}?`} onDone={areas.reload} onSubmit={() => api.del(`/coverage-areas/${a.id}`)} /> },
              ]}
            />
          )}
        </Load>
        <Reveal title="New coverage area">
          <ActionForm
            submit="Create area"
            onDone={areas.reload}
            fields={[
              { name: 'name', label: 'Name', required: true },
              deptField,
              ...(['min_lat', 'max_lat', 'min_lng', 'max_lng'] as const).map((n) => ({ name: n, label: label(n), type: 'number' as const, required: true })),
            ]}
            onSubmit={(v) => api.post('/coverage-areas', v)}
          />
        </Reveal>
      </Card>
    </div>
  );
}

function Users() {
  const departments = useDepartments();
  const platform = useSession((s) => s.user?.role === 'platform_admin');
  const [role, setRole] = useState('');
  const [q, setQ] = useState('');
  const [version, setVersion] = useState(0);
  const [editing, setEditing] = useState<User>();
  const reload = () => setVersion((v) => v + 1);
  const staffRoles = [...(platform ? ['municipal_admin'] : []), 'department_manager', 'dispatcher', 'field_worker', 'inspector', 'auditor'];
  return (
    <Card title="Users">
      <div className="row">
        <label>
          Search
          <input value={q} onChange={(e) => setQ(e.target.value)} />
        </label>
        <Select label="Role" value={role} onChange={setRole} options={['municipal_admin', 'department_manager', 'dispatcher', 'field_worker', 'inspector', 'auditor', 'citizen']} />
      </div>
      <PagedTable<User>
        path="/users"
        query={{ role, q }}
        reloadKey={version}
        rowKey={(u) => u.id}
        columns={[
          { head: 'Name', cell: (u) => u.full_name },
          { head: 'Email', cell: (u) => u.email },
          { head: 'Role', cell: (u) => label(u.role) },
          { head: 'Department', cell: (u) => departments.name(u.department_id) },
          { head: 'Status', cell: (u) => <Badge value={u.status} /> },
          { head: 'Edit', cell: (u) => <button type="button" className="secondary" onClick={() => setEditing(u)}>Edit</button> },
        ]}
      />
      {editing && (
        <div className="card">
          <h3>Edit {editing.full_name}</h3>
          <ActionForm
            key={editing.id}
            submit="Save user"
            keep
            onDone={reload}
            fields={[
              { name: 'full_name', label: 'Full name', value: editing.full_name },
              { name: 'role', label: 'Change role', type: 'select', options: staffRoles },
              { name: 'department_id', label: 'Change department', type: 'select', options: departments.options },
              { name: 'status', label: 'Status', type: 'select', options: ['active', 'suspended', 'deactivated'], value: editing.status },
            ]}
            onSubmit={(v) => api.patch(`/users/${editing.id}`, v)}
          />
        </div>
      )}
      <Reveal title="New staff account">
        <ActionForm
          submit="Create user"
          onDone={reload}
          fields={[
            { name: 'full_name', label: 'Full name', required: true },
            { name: 'email', label: 'Email', type: 'email', required: true },
            { name: 'password', label: 'Initial password', type: 'password', required: true, minLength: 10 },
            { name: 'role', label: 'Role', type: 'select', required: true, options: staffRoles },
            { name: 'department_id', label: 'Department', type: 'select', options: departments.options },
          ]}
          onSubmit={(v) => api.post('/users', v)}
        />
      </Reveal>
    </Card>
  );
}
