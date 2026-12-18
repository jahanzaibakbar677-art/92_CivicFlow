import { useState } from 'react';
import { Link, useNavigate, useSearchParams } from 'react-router';
import { api, withQuery } from '../api/client';
import type { Paged, ServiceRequest, WorkOrder, WorkOrderDetail } from '../api/types';
import { useCan, useSession } from '../auth/store';
import { ActionForm } from '../components/ActionForm';
import { Badge, Card, Load, Page, PagedTable, Select, type Column } from '../components/ui';
import { dateTime, money } from '../lib/format';
import { useDepartments } from '../lib/names';
import { useApi } from '../lib/useApi';

const STATUSES = ['draft', 'scheduled', 'in_progress', 'on_hold', 'pending_inspection', 'rework', 'completed', 'cancelled'] as const;

export const workOrderColumns: Column<WorkOrder>[] = [
  { head: 'Work order', cell: (w) => <Link to={`/work-orders/${w.id}`}>{w.reference}: {w.title}</Link> },
  { head: 'Status', cell: (w) => <Badge value={w.status} /> },
  { head: 'Priority', cell: (w) => <Badge value={w.priority} /> },
  { head: 'Planned start', cell: (w) => dateTime(w.planned_start) },
  { head: 'Estimate', cell: (w) => money(w.estimated_cost_cents) },
];

export function WorkOrders() {
  const can = useCan();
  const departments = useDepartments();
  const [params] = useSearchParams();
  const [status, setStatus] = useState(params.get('status') ?? '');
  const [department, setDepartment] = useState('');
  const [q, setQ] = useState('');
  return (
    <Page title="Work orders" actions={can('manage_work_orders') && <Link className="button" to="/work-orders/new">New work order</Link>}>
      <Card>
        <div className="row">
          <label>
            Search
            <input value={q} onChange={(e) => setQ(e.target.value)} />
          </label>
          <Select label="Status" value={status} onChange={setStatus} options={STATUSES} />
          <Select label="Department" value={department} onChange={setDepartment} options={departments.options} />
        </div>
      </Card>
      <Card>
        <PagedTable<WorkOrder> path="/work-orders" query={{ status, department_id: department, q }} columns={workOrderColumns} rowKey={(w) => w.id} empty="No work orders." />
      </Card>
    </Page>
  );
}

export function NewWorkOrder() {
  const navigate = useNavigate();
  const departments = useDepartments();
  const own = useSession((s) => s.user?.department_id);
  const [params] = useSearchParams();
  const preselected = params.get('request');
  const approved = useApi<Paged<ServiceRequest>>(withQuery('/requests', { status: 'approved', per_page: 100 }));
  return (
    <Page title="New work order">
      <Card>
        <Load of={approved}>
          {({ data }) => {
            const chosen = data.find((r) => r.id === preselected);
            return (
              <ActionForm
                key={chosen?.id ?? 'blank'}
                submit="Create work order"
                keep
                fields={[
                  { name: 'title', label: 'Title', required: true, maxLength: 150, value: chosen?.title },
                  { name: 'scope', label: 'Scope of work', type: 'textarea', required: true, maxLength: 4000, value: chosen?.description },
                  { name: 'department_id', label: 'Department', type: 'select', required: true, options: departments.options, value: chosen?.department_id ?? own },
                  { name: 'priority', label: 'Priority', type: 'select', required: true, options: ['low', 'medium', 'high', 'urgent'], value: chosen?.priority ?? 'medium' },
                  { name: 'request_ids', label: 'Approved requests covered', type: 'multi', options: data.map((r) => ({ value: r.id, label: `${r.reference}: ${r.title}` })), value: chosen ? [chosen.id] : [] },
                  { name: 'estimated_cost_cents', label: 'Estimated cost', type: 'money', min: 0 },
                  { name: 'planned_start', label: 'Planned start', type: 'datetime' },
                  { name: 'planned_end', label: 'Planned end', type: 'datetime' },
                  { name: 'requires_inspection', label: 'Requires inspection before approval', type: 'checkbox', value: true },
                ]}
                onSubmit={(v) => api.post<WorkOrderDetail>('/work-orders', v).then((w) => navigate(`/work-orders/${w.id}`))}
              />
            );
          }}
        </Load>
      </Card>
    </Page>
  );
}
