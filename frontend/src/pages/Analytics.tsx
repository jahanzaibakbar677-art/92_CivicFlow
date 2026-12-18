import { useState } from 'react';
import { withQuery } from '../api/client';
import type { CountRow, DepartmentLoad, GeoCell, PerformanceStats, RequestBreakdown, SatisfactionStats, WorkOrderStats, BudgetLine } from '../api/types';
import { useCan } from '../auth/store';
import { Card, Load, Page, Stat, Table } from '../components/ui';
import { hours, label, percent } from '../lib/format';
import { useApi } from '../lib/useApi';
import { BudgetTable } from './Finance';

export function Bars({ rows }: { rows: CountRow[] }) {
  const max = Math.max(1, ...rows.map((r) => r.count));
  return (
    <Table<CountRow>
      rows={rows}
      rowKey={(r) => r.key}
      empty="No data in this period."
      columns={[
        { head: 'Group', cell: (r) => label(r.label) },
        { head: 'Count', cell: (r) => r.count },
        { head: 'Share', cell: (r) => <div className="bar" aria-hidden><span style={{ width: `${(r.count / max) * 100}%` }} /></div> },
      ]}
    />
  );
}

export function Analytics() {
  const can = useCan();
  const [range, setRange] = useState({ from: '', to: '' });
  const query = {
    from: range.from ? new Date(`${range.from}T00:00:00`).toISOString() : undefined,
    to: range.to ? new Date(`${range.to}T23:59:59`).toISOString() : undefined,
  };
  const url = (name: string) => withQuery(`/analytics/${name}`, query);
  const performance = useApi<PerformanceStats>(url('performance'));
  const requests = useApi<RequestBreakdown>(url('requests'));
  const orders = useApi<WorkOrderStats>(url('work-orders'));
  const satisfaction = useApi<SatisfactionStats>(url('satisfaction'));
  const departments = useApi<DepartmentLoad[]>(url('departments'));
  const geography = useApi<GeoCell[]>(url('geography'));
  const budgets = useApi<BudgetLine[]>(can('view_finance') ? withQuery('/budgets', { fiscal_year: new Date().getFullYear() }) : null);

  return (
    <Page
      title="Analytics"
      actions={(['from', 'to'] as const).map((key) => (
        <label key={key}>
          {label(key)}
          <input type="date" value={range[key]} onChange={(e) => setRange({ ...range, [key]: e.target.value })} />
        </label>
      ))}
    >
      <Load of={performance}>
        {(p) => (
          <div className="stats">
            <Stat title="Resolved" value={p.resolved_count} />
            <Stat title="Average resolution time" value={hours(p.average_resolution_hours)} />
            <Stat title="SLA compliance" value={percent(p.resolution_sla_compliance_percent)} />
            <Stat title="Open and overdue" value={p.open_overdue_count} />
            <Stat title="Work order completion" value={percent(orders.data?.completion_rate_percent)} />
            <Stat title="Average rating" value={satisfaction.data?.average_rating?.toFixed(1) ?? '—'} />
          </div>
        )}
      </Load>
      <div className="grid">
        <Card title="Requests by status"><Load of={requests}>{(r) => <Bars rows={r.by_status} />}</Load></Card>
        <Card title="Requests by category"><Load of={requests}>{(r) => <Bars rows={r.by_category} />}</Load></Card>
        <Card title="Work orders by status"><Load of={orders}>{(r) => <Bars rows={r.by_status} />}</Load></Card>
        <Card title="Satisfaction ratings"><Load of={satisfaction}>{(s) => <Bars rows={s.by_rating} />}</Load></Card>
      </div>
      <Card title="Department load">
        <Load of={departments}>
          {(rows) => (
            <Table<DepartmentLoad>
              rows={rows}
              rowKey={(d) => d.department_id}
              columns={[
                { head: 'Department', cell: (d) => d.department_name },
                { head: 'Open requests', cell: (d) => d.open_requests },
                { head: 'Overdue', cell: (d) => d.overdue_requests },
                { head: 'Open work orders', cell: (d) => d.open_work_orders },
                { head: 'Field workers', cell: (d) => d.active_field_workers },
              ]}
            />
          )}
        </Load>
      </Card>
      {can('view_finance') && <Card title="Budget this year"><Load of={budgets}>{(b) => <BudgetTable lines={b} />}</Load></Card>}
      <Card title="Where issues are reported">
        <p className="muted">Grid cells from request coordinates. No map provider is configured; each link opens OpenStreetMap.</p>
        <Load of={geography}>
          {(cells) => (
            <Table<GeoCell>
              rows={cells}
              rowKey={(c) => `${c.latitude},${c.longitude}`}
              empty="No located requests."
              columns={[
                { head: 'Area (lat, lng)', cell: (c) => <a href={`https://www.openstreetmap.org/#map=15/${c.latitude}/${c.longitude}`} target="_blank" rel="noreferrer">{c.latitude.toFixed(3)}, {c.longitude.toFixed(3)}</a> },
                { head: 'Total', cell: (c) => c.total },
                { head: 'Open', cell: (c) => c.open },
              ]}
            />
          )}
        </Load>
      </Card>
    </Page>
  );
}
