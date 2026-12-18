import { Link } from 'react-router';
import { withQuery, type Query } from '../api/client';
import type {
  Assignment, AuditEntry, BudgetLine, DepartmentUpdate, Inspection, Notification, Paged, PerformanceStats,
  ServiceRequest, WorkOrder, WorkOrderStats,
} from '../api/types';
import { useCan, useSession } from '../auth/store';
import { Badge, Card, Load, Stat, Page, Table } from '../components/ui';
import { dateTime, label, percent } from '../lib/format';
import { useDepartments, useStaff } from '../lib/names';
import { useApi } from '../lib/useApi';
import { auditColumns } from './Audit';
import { BudgetTable } from './Finance';
import { requestColumns } from './Requests';
import { workOrderColumns } from './WorkOrders';

/** A stat showing how many records match a list query. */
function Count({ title, path, query, to }: { title: string; path: string; query?: Query; to: string }) {
  const result = useApi<Paged<unknown>>(withQuery(path, { ...query, per_page: 1 }));
  return <Stat title={title} to={to} value={result.error ? '!' : (result.data?.pagination.total ?? '…')} />;
}

const TITLES = {
  platform_admin: 'Platform administration',
  municipal_admin: 'Municipal overview',
  department_manager: 'Department overview',
  dispatcher: 'Dispatch desk',
  field_worker: 'My work',
  inspector: 'My inspections',
  citizen: 'My city services',
  auditor: 'Audit overview',
} as const;

export function Dashboard() {
  const user = useSession((s) => s.user)!;
  const role = user.role;
  const can = useCan();
  const citizen = role === 'citizen';
  const triage = can('triage_requests');
  const oversight = ['platform_admin', 'municipal_admin', 'auditor'].includes(role);
  const field = role === 'field_worker';

  return (
    <Page title={TITLES[role]} actions={citizen && <Link className="button" to="/requests/new">Report a problem</Link>}>
      <div className="stats">
        {citizen && (
          <>
            <Count title="All my requests" path="/requests" to="/requests" />
            <Count title="Waiting for my information" path="/requests" query={{ status: 'info_requested' }} to="/requests?status=info_requested" />
            <Count title="Awaiting my confirmation" path="/requests" query={{ status: 'resolved' }} to="/requests?status=resolved" />
          </>
        )}
        {(triage || role === 'auditor') && (
          <>
            <Count title="Incoming" path="/requests" query={{ status: 'submitted' }} to="/requests?status=submitted" />
            <Count title="Under review" path="/requests" query={{ status: 'under_review' }} to="/requests?status=under_review" />
            <Count title="Approved, awaiting work" path="/requests" query={{ status: 'approved' }} to="/requests?status=approved" />
            <Count title="Overdue requests" path="/requests" query={{ overdue: true }} to="/requests?overdue=true" />
          </>
        )}
        {can('view_work_orders') && !field && role !== 'inspector' && (
          <>
            <Count title="Work in progress" path="/work-orders" query={{ status: 'in_progress' }} to="/work-orders?status=in_progress" />
            <Count title="Awaiting inspection or approval" path="/work-orders" query={{ status: 'pending_inspection' }} to="/work-orders?status=pending_inspection" />
          </>
        )}
        {field && (
          <>
            <Count title="Scheduled" path="/work-orders" query={{ status: 'scheduled' }} to="/work-orders?status=scheduled" />
            <Count title="In progress" path="/work-orders" query={{ status: 'in_progress' }} to="/work-orders?status=in_progress" />
            <Count title="Needs rework" path="/work-orders" query={{ status: 'rework' }} to="/work-orders?status=rework" />
          </>
        )}
        {role === 'inspector' && (
          <>
            <Count title="Scheduled inspections" path="/inspections" query={{ status: 'scheduled' }} to="/inspections" />
            <Count title="Passed" path="/inspections" query={{ status: 'passed' }} to="/inspections" />
            <Count title="Failed" path="/inspections" query={{ status: 'failed' }} to="/inspections" />
          </>
        )}
        <Count title="Unread notifications" path="/notifications" query={{ unread: true }} to="/notifications" />
      </div>

      {can('view_analytics') && <Performance />}
      {(citizen || triage || role === 'auditor') && <RecentRequests title={citizen ? 'My recent requests' : 'Latest requests'} />}
      {(field || role === 'department_manager') && <RecentWork title={field ? 'My assigned work' : 'Department work orders'} />}
      {field && <MyAssignments userId={user.id} />}
      {role === 'inspector' && <UpcomingInspections />}
      {(oversight || role === 'department_manager') && can('view_finance') && <Budgets />}
      {can('view_audit') && <RecentAudit />}
      {citizen && <Announcements />}
      <RecentActivity />
    </Page>
  );
}

function Performance() {
  const performance = useApi<PerformanceStats>('/analytics/performance');
  const orders = useApi<WorkOrderStats>('/analytics/work-orders');
  return (
    <Load of={performance}>
      {(p) => (
        <div className="stats">
          <Stat title="SLA compliance" value={percent(p.resolution_sla_compliance_percent)} to="/analytics" />
          <Stat title="Requests resolved" value={p.resolved_count} to="/analytics" />
          <Stat title="Work order completion" value={percent(orders.data?.completion_rate_percent)} to="/analytics" />
        </div>
      )}
    </Load>
  );
}

function RecentRequests({ title }: { title: string }) {
  const departments = useDepartments();
  const list = useApi<Paged<ServiceRequest>>('/requests?per_page=5&sort=created_at&order=desc');
  return (
    <Card title={title}>
      <Load of={list}>{(r) => <Table rows={r.data} columns={requestColumns(departments.name)} rowKey={(x) => x.id} empty="No requests yet." />}</Load>
    </Card>
  );
}

function RecentWork({ title }: { title: string }) {
  const list = useApi<Paged<WorkOrder>>('/work-orders?per_page=8');
  return (
    <Card title={title}>
      <Load of={list}>{(r) => <Table rows={r.data} columns={workOrderColumns} rowKey={(x) => x.id} empty="No work assigned." />}</Load>
    </Card>
  );
}

function MyAssignments({ userId }: { userId: string }) {
  const list = useApi<Paged<Assignment>>(withQuery('/assignments', { user_id: userId, from: new Date(new Date().setHours(0, 0, 0, 0)).toISOString(), per_page: 8 }));
  return (
    <Card title="My upcoming schedule">
      <Load of={list}>
        {(r) => (
          <Table<Assignment>
            rows={r.data}
            rowKey={(a) => a.id}
            empty="Nothing scheduled."
            columns={[
              { head: 'From', cell: (a) => dateTime(a.starts_at) },
              { head: 'To', cell: (a) => dateTime(a.ends_at) },
              { head: 'State', cell: (a) => <Badge value={a.status} /> },
              { head: 'Work order', cell: (a) => <Link to={`/work-orders/${a.work_order_id}`}>Open</Link> },
            ]}
          />
        )}
      </Load>
    </Card>
  );
}

function UpcomingInspections() {
  const list = useApi<Paged<Inspection>>('/inspections?status=scheduled&per_page=8');
  return (
    <Card title="Assigned to me">
      <Load of={list}>
        {(r) => (
          <Table<Inspection>
            rows={r.data}
            rowKey={(i) => i.id}
            empty="No inspections waiting."
            columns={[
              { head: 'Scheduled', cell: (i) => dateTime(i.scheduled_at) },
              { head: 'Inspection', cell: (i) => <Link to={`/inspections/${i.id}`}>Open checklist</Link> },
            ]}
          />
        )}
      </Load>
    </Card>
  );
}

function Budgets() {
  const list = useApi<BudgetLine[]>(withQuery('/budgets', { fiscal_year: new Date().getFullYear() }));
  return (
    <Card title="Budgets this year">
      <Load of={list}>{(b) => <BudgetTable lines={b} />}</Load>
    </Card>
  );
}

function RecentAudit() {
  const staff = useStaff();
  const list = useApi<Paged<AuditEntry>>('/audit-logs?per_page=6');
  return (
    <Card title="Administrative and workflow activity" actions={<Link to="/audit">Full audit</Link>}>
      <Load of={list}>{(r) => <Table rows={r.data} columns={auditColumns(staff.name)} rowKey={(a) => a.id} />}</Load>
    </Card>
  );
}

function Announcements() {
  const list = useApi<Paged<DepartmentUpdate>>('/department-updates?per_page=3');
  return (
    <Card title="City announcements">
      <Load of={list}>
        {(r) =>
          r.data.length ? (
            <>{r.data.map((u) => <p key={u.id}><strong>{u.title}</strong><br />{u.body}</p>)}</>
          ) : (
            <p className="empty">No announcements.</p>
          )
        }
      </Load>
    </Card>
  );
}

function RecentActivity() {
  const list = useApi<Paged<Notification>>('/notifications?per_page=5');
  return (
    <Card title="Recent activity">
      <Load of={list}>
        {(r) => (
          <ul className="timeline">
            {r.data.length === 0 && <li className="muted">No recent activity.</li>}
            {r.data.map((n) => (
              <li key={n.id}>
                <strong>{label(n.title)}</strong> <span className="muted">{dateTime(n.created_at)}</span>
                <div>{n.request_id ? <Link to={`/requests/${n.request_id}`}>{n.body}</Link> : n.body}</div>
              </li>
            ))}
          </ul>
        )}
      </Load>
    </Card>
  );
}
