import { useState } from 'react';
import { Link, useNavigate, useSearchParams } from 'react-router';
import { api } from '../api/client';
import type { RequestDetail, ServiceRequest } from '../api/types';
import { useCan } from '../auth/store';
import { ActionForm } from '../components/ActionForm';
import { Badge, Card, Page, PagedTable, Select, type Column } from '../components/ui';
import { dateTime } from '../lib/format';
import { useCategories, useDepartments } from '../lib/names';

const STATUSES = ['submitted', 'under_review', 'info_requested', 'approved', 'in_progress', 'resolved', 'closed', 'rejected', 'cancelled', 'duplicate'] as const;
const PRIORITIES = ['low', 'medium', 'high', 'urgent'] as const;

export function requestColumns(department: (id: string) => string): Column<ServiceRequest>[] {
  return [
    { head: 'Request', cell: (r) => <Link to={`/requests/${r.id}`}>{r.reference}: {r.title}</Link> },
    { head: 'Status', cell: (r) => <Badge value={r.status} /> },
    { head: 'Priority', cell: (r) => <Badge value={r.priority} /> },
    { head: 'Department', cell: (r) => department(r.department_id) },
    {
      head: 'Resolve by',
      cell: (r) => {
        const settled = ['resolved', 'closed', 'rejected', 'cancelled', 'duplicate'].includes(r.status);
        return (
          <>
            {dateTime(r.resolution_due_at)}
            {!settled && new Date(r.resolution_due_at) < new Date() && <> <Badge value="breached" /></>}
          </>
        );
      },
    },
  ];
}

export function Requests() {
  const can = useCan();
  const departments = useDepartments();
  const categories = useCategories();
  const [params, setParams] = useSearchParams();
  const value = (key: string) => params.get(key) ?? '';
  const set = (key: string, next: string) =>
    setParams(
      (p) => {
        if (next) p.set(key, next);
        else p.delete(key);
        return p;
      },
      { replace: true },
    );
  const [near, setNear] = useState({ near_lat: '', near_lng: '', radius_m: '' });
  const useNear = near.near_lat && near.near_lng && near.radius_m;

  return (
    <Page
      title={can('create_request') ? 'My requests' : 'Service requests'}
      actions={can('create_request') && <Link className="button" to="/requests/new">New request</Link>}
    >
      <Card>
        <div className="row">
          <label>
            Search
            <input value={value('q')} onChange={(e) => set('q', e.target.value)} placeholder="Title, address, reference" />
          </label>
          <Select label="Status" value={value('status')} onChange={(v) => set('status', v)} options={STATUSES} />
          <Select label="Priority" value={value('priority')} onChange={(v) => set('priority', v)} options={PRIORITIES} />
          <Select label="Category" value={value('category_id')} onChange={(v) => set('category_id', v)} options={categories.options} />
          {!can('create_request') && (
            <Select label="Department" value={value('department_id')} onChange={(v) => set('department_id', v)} options={departments.options} />
          )}
          <Select label="Sort by" value={value('sort')} onChange={(v) => set('sort', v)} all="Default" options={['created_at', 'priority', 'resolution_due_at']} />
          <label className="check">
            <input type="checkbox" checked={value('overdue') === 'true'} onChange={(e) => set('overdue', e.target.checked ? 'true' : '')} />
            Overdue only
          </label>
        </div>
        {!can('create_request') && (
          <details>
            <summary className="muted">Filter by location</summary>
            <div className="row">
              {(['near_lat', 'near_lng', 'radius_m'] as const).map((key) => (
                <label key={key}>
                  {{ near_lat: 'Latitude', near_lng: 'Longitude', radius_m: 'Radius (m)' }[key]}
                  <input type="number" step="any" value={near[key]} onChange={(e) => setNear({ ...near, [key]: e.target.value })} />
                </label>
              ))}
            </div>
          </details>
        )}
      </Card>
      <Card>
        <PagedTable<ServiceRequest>
          path="/requests"
          query={{
            q: value('q'),
            status: value('status'),
            priority: value('priority'),
            category_id: value('category_id'),
            department_id: value('department_id'),
            overdue: value('overdue'),
            sort: value('sort'),
            ...(useNear ? near : {}),
          }}
          columns={requestColumns(departments.name)}
          rowKey={(r) => r.id}
          empty="No requests match."
        />
      </Card>
    </Page>
  );
}

export function NewRequest() {
  const navigate = useNavigate();
  const categories = useCategories();
  // One key per form: a retried submission returns the original request instead of a second one.
  const [key] = useState(() => crypto.randomUUID());
  return (
    <Page title="Report a problem">
      <Card>
        <ActionForm
          submit="Submit request"
          keep
          fields={[
            { name: 'category_id', label: 'Category', type: 'select', required: true, options: categories.options },
            { name: 'title', label: 'Title', required: true, maxLength: 150 },
            { name: 'description', label: 'What is wrong?', type: 'textarea', required: true, maxLength: 4000 },
            { name: 'severity', label: 'How serious is it?', type: 'select', options: ['minor', 'moderate', 'major', 'critical'], help: 'Sets the starting priority. Staff may change it.' },
            { name: 'address', label: 'Address', required: true, maxLength: 300 },
            { name: 'latitude', label: 'Latitude (optional)', type: 'number', min: -90, max: 90 },
            { name: 'longitude', label: 'Longitude (optional)', type: 'number', min: -180, max: 180 },
          ]}
          onSubmit={(v) =>
            api.post<RequestDetail>('/requests', v, { 'Idempotency-Key': key }).then((r) => navigate(`/requests/${r.id}`))
          }
        />
      </Card>
    </Page>
  );
}
