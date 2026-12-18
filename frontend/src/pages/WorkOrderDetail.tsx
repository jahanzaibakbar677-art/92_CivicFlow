import { Link, useParams } from 'react-router';
import { api, withQuery } from '../api/client';
import type {
  Assignment, AuditEntry, CostSummary, Crew, Defect, Equipment, Inspection, Material, Paged, Progress,
  ResourceLine, ServiceRequest, Task, WorkOrderDetail, WorkOrderStatus,
} from '../api/types';
import { useCan } from '../auth/store';
import { ActionForm } from '../components/ActionForm';
import { Badge, Card, Facts, Load, Page, Reveal, Table } from '../components/ui';
import { dateTime, label, money } from '../lib/format';
import { useDepartments, useStaff } from '../lib/names';
import { useApi, type Loadable } from '../lib/useApi';

export function WorkOrderDetailPage() {
  const { id } = useParams();
  const order = useApi<WorkOrderDetail>(`/work-orders/${id}`);
  return <Load of={order}>{(w) => <Detail order={w} source={order} />}</Load>;
}

function Detail({ order: w, source }: { order: WorkOrderDetail; source: Loadable<WorkOrderDetail> }) {
  const can = useCan();
  const departments = useDepartments();
  const staff = useStaff();
  const base = `/work-orders/${w.id}`;
  const progress = useApi<Progress[]>(`${base}/progress`);
  const materials = useApi<ResourceLine[]>(can('view_resources') ? `${base}/materials` : null);
  const costs = useApi<CostSummary>(can('view_finance') ? `${base}/costs` : null);
  const defects = useApi<Defect[]>(`${base}/defects`);
  const inspections = useApi<Paged<Inspection>>(can('view_inspections') ? withQuery('/inspections', { work_order_id: w.id }) : null);
  const history = useApi<AuditEntry[]>(can('manage_work_orders') || can('view_audit') ? `${base}/history` : null);
  const reload = () => {
    source.reload();
    progress.reload();
    materials.reload();
    costs.reload();
    defects.reload();
    inspections.reload();
    history.reload();
  };

  const closed = w.status === 'completed' || w.status === 'cancelled';
  const active = ['in_progress', 'on_hold', 'rework'].includes(w.status);
  const setStatus = (status: WorkOrderStatus) => () => api.post(`${base}/status`, { status, version: w.version });
  const move = (show: boolean, status: WorkOrderStatus, text: string, extra: { danger?: boolean; confirm?: string } = {}) =>
    show && <ActionForm key={status} submit={text} onSubmit={setStatus(status)} onDone={reload} {...extra} />;
  const passed = inspections.data?.data.some((i) => i.status === 'passed');

  return (
    <Page title={`${w.reference}: ${w.title}`} actions={<Badge value={w.status} />}>
      <Card>
        <p>{w.scope}</p>
        <Facts
          items={[
            ['Department', departments.name(w.department_id)],
            ['Priority', <Badge value={w.priority} />],
            ['Planned', `${dateTime(w.planned_start)} to ${dateTime(w.planned_end)}`],
            ['Started', dateTime(w.started_at)],
            ['Submitted', dateTime(w.submitted_at)],
            ['Completed', dateTime(w.completed_at)],
            ['Inspection', w.requires_inspection ? 'Required' : 'Not required'],
            ['Estimate', money(w.estimated_cost_cents)],
          ]}
        />
        {w.completion_notes && <p><strong>Completion notes:</strong> {w.completion_notes}</p>}
        <p>
          <strong>Requests: </strong>
          {w.requests.length === 0 && <span className="muted">none</span>}
          {w.requests.map((r) => (
            <span key={r.id}><Link to={`/requests/${r.id}`}>{r.reference}</Link> <Badge value={r.status} /> </span>
          ))}
        </p>
        <div className="row">
          {can('manage_work_orders') && move(w.status === 'draft', 'scheduled', 'Schedule')}
          {can('update_progress') && move(w.status === 'scheduled', 'in_progress', 'Start work')}
          {can('update_progress') && move(w.status === 'on_hold' || w.status === 'rework', 'in_progress', 'Resume work')}
          {can('update_progress') && move(w.status === 'in_progress', 'on_hold', 'Put on hold')}
          {can('manage_work_orders') && move(['draft', 'scheduled', 'in_progress', 'on_hold'].includes(w.status), 'cancelled', 'Cancel work order', { danger: true, confirm: 'Cancel this work order?' })}
        </div>
      </Card>

      {w.status === 'in_progress' && can('update_progress') && (
        <Card title="Submit completion">
          <ActionForm
            submit="Submit for review"
            onDone={reload}
            fields={[{ name: 'completion_notes', label: 'Completion notes', type: 'textarea', required: true, maxLength: 4000, help: 'All tasks must be done or skipped.' }]}
            onSubmit={(v) => api.post(`${base}/submit-completion`, { ...v, version: w.version })}
          />
        </Card>
      )}

      {w.status === 'pending_inspection' && (
        <Card title="Completion review">
          {w.requires_inspection && !passed && <p className="muted">A passed inspection is needed before approval.</p>}
          {can('approve_completion') && (
            <>
              <ActionForm submit="Approve and complete" onDone={reload} success="Work order completed." onSubmit={() => api.post(`${base}/approve`, { version: w.version })} />
              <Reveal title="Send back for rework">
                <ActionForm
                  submit="Request rework"
                  onDone={reload}
                  fields={[{ name: 'reason', label: 'Reason', type: 'textarea', required: true, maxLength: 2000 }]}
                  onSubmit={(v) => api.post(`${base}/rework`, { ...v, version: w.version })}
                />
              </Reveal>
            </>
          )}
          {can('schedule_inspections') && w.requires_inspection && !passed && staff.options('inspector').length === 0 && (
            // The API limits a department manager's staff list to their department, so no inspectors appear.
            <p className="muted">No inspectors are visible to your account. Ask a dispatcher or municipal administrator to schedule the inspection.</p>
          )}
          {can('schedule_inspections') && w.requires_inspection && !passed && staff.options('inspector').length > 0 && (
            <Reveal title="Schedule an inspection">
              <ActionForm
                submit="Schedule inspection"
                onDone={reload}
                fields={[
                  { name: 'inspector_id', label: 'Inspector', type: 'select', required: true, options: staff.options('inspector') },
                  { name: 'scheduled_at', label: 'Date and time', type: 'datetime', required: true },
                  { name: 'checklist', label: 'Checklist (one item per line, all required)', type: 'textarea', required: true, value: 'Work matches the scope\nSite is safe and clean' },
                ]}
                onSubmit={({ checklist, ...v }) =>
                  api.post(`${base}/inspections`, {
                    ...v,
                    items: String(checklist).split('\n').map((l) => l.trim()).filter(Boolean).map((l) => ({ label: l, required: true })),
                  })
                }
              />
            </Reveal>
          )}
        </Card>
      )}

      <div className="grid">
        <Card title="Tasks">
          {w.tasks.length === 0 && <p className="empty">No tasks yet.</p>}
          {w.tasks.map((t: Task) => (
            <div key={t.id}>
              <p>
                <strong>{t.title}</strong> <Badge value={t.status} /> {t.progress_percent}%
                <br />
                <span className="muted">
                  {t.description} {t.assigned_user_id && `Assigned: ${staff.name(t.assigned_user_id)}.`} {t.actual_minutes} of {t.estimated_minutes} min
                </span>
              </p>
              {can('update_progress') && active && (
                <Reveal title={`Update "${t.title}"`}>
                  <ActionForm
                    submit="Save progress"
                    onDone={reload}
                    fields={[
                      { name: 'status', label: 'Status', type: 'select', options: ['pending', 'in_progress', 'done', 'skipped'] },
                      { name: 'progress_percent', label: 'Progress %', type: 'number', min: 0, max: 100, step: '1' },
                      { name: 'minutes_worked', label: 'Minutes worked now', type: 'number', min: 1, max: 1440, step: '1', help: 'Creates a labour cost.' },
                      { name: 'note', label: 'Note', type: 'textarea', maxLength: 2000 },
                    ]}
                    onSubmit={(v) => api.patch(`/tasks/${t.id}`, v)}
                  />
                </Reveal>
              )}
            </div>
          ))}
          {can('manage_work_orders') && !closed && (
            <Reveal title="Add task">
              <ActionForm
                submit="Add task"
                onDone={reload}
                fields={[
                  { name: 'title', label: 'Title', required: true, maxLength: 150 },
                  { name: 'description', label: 'Description', maxLength: 2000 },
                  { name: 'assigned_user_id', label: 'Assign to', type: 'select', options: staff.options('field_worker', w.department_id) },
                  { name: 'estimated_minutes', label: 'Estimated minutes', type: 'number', min: 0, step: '1' },
                ]}
                onSubmit={(v) => api.post(`${base}/tasks`, v)}
              />
            </Reveal>
          )}
        </Card>

        <Assignments order={w} onChange={reload} />

        <Card title="Progress log">
          <Load of={progress}>
            {(list) => (
              <ul className="timeline">
                {list.length === 0 && <li className="muted">No entries yet.</li>}
                {list.map((p) => (
                  <li key={p.id}>
                    <strong>{p.author_name}</strong> <span className="muted">{dateTime(p.created_at)}</span>
                    <div>{p.note}</div>
                  </li>
                ))}
              </ul>
            )}
          </Load>
          {can('update_progress') && !closed && (
            <ActionForm
              submit="Add note"
              onDone={reload}
              fields={[{ name: 'note', label: 'Progress note', type: 'textarea', required: true, maxLength: 2000 }]}
              onSubmit={(v) => api.post(`${base}/progress`, v)}
            />
          )}
        </Card>

        {can('view_resources') && <Materials order={w} lines={materials} onChange={reload} />}

        {can('view_finance') && (
          <Card title="Costs">
            <Load of={costs}>
              {(c) => (
                <Facts
                  items={[
                    ['Estimated', money(c.estimated_cost_cents)],
                    ['Labour', money(c.actual_labor_cost_cents)],
                    ['Material', money(c.actual_material_cost_cents)],
                    ['Other', money(c.actual_other_cost_cents)],
                    ['Actual total', money(c.actual_total_cents)],
                    ['Variance', money(c.variance_cents)],
                  ]}
                />
              )}
            </Load>
          </Card>
        )}

        <Card title="Inspections and defects">
          {inspections.data?.data.map((i) => (
            <p key={i.id}><Link to={`/inspections/${i.id}`}>Inspection {dateTime(i.scheduled_at)}</Link> <Badge value={i.status} /></p>
          ))}
          <Load of={defects}>
            {(list) => (
              <Table<Defect>
                rows={list}
                rowKey={(d) => d.id}
                empty="No defects recorded."
                columns={[
                  { head: 'Defect', cell: (d) => d.description },
                  { head: 'Severity', cell: (d) => <Badge value={d.severity} /> },
                  { head: 'State', cell: (d) => label(d.status) },
                ]}
              />
            )}
          </Load>
        </Card>

        {can('manage_work_orders') && !closed && <EditOrder order={w} onChange={reload} />}

        {history.data && (
          <Card title="History">
            <ul className="timeline">
              {history.data.map((h) => (
                <li key={h.id}>
                  {label(h.action.replace('.', ' '))} <span className="muted">{dateTime(h.created_at)}</span>
                </li>
              ))}
            </ul>
          </Card>
        )}
      </div>
    </Page>
  );
}

function EditOrder({ order: w, onChange }: { order: WorkOrderDetail; onChange: () => void }) {
  const approved = useApi<Paged<ServiceRequest>>(withQuery('/requests', { status: 'approved', department_id: w.department_id, per_page: 100 }));
  const linked = new Set(w.requests.map((r) => r.id));
  return (
    <Card title="Plan">
      <ActionForm
        key={w.version}
        submit="Save plan"
        keep
        onDone={onChange}
        fields={[
          { name: 'title', label: 'Title', value: w.title, maxLength: 150 },
          { name: 'scope', label: 'Scope', type: 'textarea', value: w.scope, maxLength: 4000 },
          { name: 'priority', label: 'Priority', type: 'select', options: ['low', 'medium', 'high', 'urgent'], value: w.priority },
          { name: 'estimated_cost_cents', label: 'Estimated cost', type: 'money', value: w.estimated_cost_cents, min: 0 },
          { name: 'planned_start', label: 'Planned start', type: 'datetime', value: w.planned_start },
          { name: 'planned_end', label: 'Planned end', type: 'datetime', value: w.planned_end },
        ]}
        onSubmit={(v) => api.patch(`/work-orders/${w.id}`, { ...v, version: w.version })}
      />
      <Reveal title="Link more approved requests">
        <ActionForm
          submit="Link requests"
          onDone={() => {
            approved.reload();
            onChange();
          }}
          fields={[{ name: 'request_ids', label: 'Requests', type: 'multi', options: (approved.data?.data ?? []).filter((r) => !linked.has(r.id)).map((r) => ({ value: r.id, label: `${r.reference}: ${r.title}` })) }]}
          onSubmit={(v) => api.post(`/work-orders/${w.id}/requests`, v)}
        />
      </Reveal>
    </Card>
  );
}

function Assignments({ order: w, onChange }: { order: WorkOrderDetail; onChange: () => void }) {
  const can = useCan();
  const staff = useStaff();
  const crews = useApi<Crew[]>(can('view_staff') ? '/crews' : null);
  const equipment = useApi<Paged<Equipment>>(can('manage_work_orders') && can('view_resources') ? withQuery('/equipment', { department_id: w.department_id, status: 'available', per_page: 100 }) : null);
  const closed = ['completed', 'cancelled', 'pending_inspection'].includes(w.status);
  const crewName = (id?: string | null) => crews.data?.find((c) => c.id === id)?.name ?? 'Crew';
  return (
    <Card title="Assignments">
      <Table<Assignment>
        rows={w.assignments}
        rowKey={(a) => a.id}
        empty="No crew or worker assigned."
        columns={[
          { head: 'Assigned', cell: (a) => (a.crew_id ? crewName(a.crew_id) : staff.name(a.user_id)) },
          { head: 'Period', cell: (a) => `${dateTime(a.starts_at)} to ${dateTime(a.ends_at)}` },
          {
            head: 'State',
            cell: (a) => (
              <>
                <Badge value={a.status} />{' '}
                {can('manage_workforce') && a.status === 'scheduled' && (
                  <ActionForm submit="Release" onDone={onChange} onSubmit={() => api.post(`/assignments/${a.id}/cancel`)} />
                )}
              </>
            ),
          },
        ]}
      />
      {can('manage_workforce') && !closed && (
        <Reveal title="Assign crew or worker">
          <ActionForm
            submit="Assign"
            onDone={onChange}
            fields={[
              { name: 'crew_id', label: 'Crew', type: 'select', options: (crews.data ?? []).filter((c) => c.department_id === w.department_id && c.active).map((c) => ({ value: c.id, label: c.name })), help: 'Choose a crew or a worker, not both.' },
              { name: 'user_id', label: 'Worker', type: 'select', options: staff.options('field_worker', w.department_id) },
              { name: 'starts_at', label: 'From', type: 'datetime', required: true, value: w.planned_start },
              { name: 'ends_at', label: 'To', type: 'datetime', required: true, value: w.planned_end },
            ]}
            onSubmit={(v) => api.post(`/work-orders/${w.id}/assignments`, v)}
          />
        </Reveal>
      )}
      {can('manage_work_orders') && !closed && w.status !== 'pending_inspection' && (
        <Reveal title="Book equipment">
          <ActionForm
            submit="Book equipment"
            success="Equipment booked."
            fields={[
              { name: 'equipment_id', label: 'Equipment', type: 'select', required: true, options: (equipment.data?.data ?? []).map((e) => ({ value: e.id, label: `${e.asset_tag}: ${e.name}` })) },
              { name: 'starts_at', label: 'From', type: 'datetime', required: true, value: w.planned_start },
              { name: 'ends_at', label: 'To', type: 'datetime', required: true, value: w.planned_end },
            ]}
            onSubmit={(v) => api.post(`/work-orders/${w.id}/equipment-bookings`, v)}
          />
        </Reveal>
      )}
    </Card>
  );
}

function Materials({ order: w, lines, onChange }: { order: WorkOrderDetail; lines: Loadable<ResourceLine[]>; onChange: () => void }) {
  const can = useCan();
  const materials = useApi<Paged<Material>>('/materials?per_page=100');
  const options = (materials.data?.data ?? []).map((m) => ({ value: m.id, label: `${m.name} (${m.stock_quantity} ${m.unit} in stock)` }));
  const closed = w.status === 'completed' || w.status === 'cancelled';
  return (
    <Card title="Materials">
      <Load of={lines}>
        {(list) => (
          <Table<ResourceLine>
            rows={list}
            rowKey={(l) => l.material_id}
            empty="No materials planned or used."
            columns={[
              { head: 'Material', cell: (l) => l.name },
              { head: 'Planned', cell: (l) => `${l.estimated_quantity} ${l.unit}` },
              { head: 'Used', cell: (l) => `${l.actual_quantity} ${l.unit}` },
              { head: 'Cost', cell: (l) => money(l.actual_cost_cents) },
            ]}
          />
        )}
      </Load>
      {can('record_usage') && ['in_progress', 'on_hold', 'rework'].includes(w.status) && (
        <Reveal title="Record material used">
          <ActionForm
            submit="Record usage"
            onDone={() => {
              materials.reload();
              onChange();
            }}
            fields={[
              { name: 'material_id', label: 'Material', type: 'select', required: true, options },
              { name: 'quantity', label: 'Quantity', type: 'number', required: true, min: 1, step: '1' },
            ]}
            onSubmit={(v) => api.post(`/work-orders/${w.id}/material-usage`, v)}
          />
        </Reveal>
      )}
      {can('manage_work_orders') && !closed && (
        <Reveal title="Set planned quantity">
          <ActionForm
            submit="Save requirement"
            onDone={onChange}
            fields={[
              { name: 'material_id', label: 'Material', type: 'select', required: true, options },
              { name: 'estimated_quantity', label: 'Planned quantity', type: 'number', required: true, min: 1, step: '1' },
            ]}
            // PUT replaces the whole list, so the other planned lines are sent back unchanged.
            onSubmit={(v) =>
              api.put(`/work-orders/${w.id}/materials`, {
                items: [
                  ...(lines.data ?? [])
                    .filter((l) => l.material_id !== v.material_id && l.estimated_quantity > 0)
                    .map((l) => ({ material_id: l.material_id, estimated_quantity: l.estimated_quantity })),
                  v,
                ],
              })
            }
          />
        </Reveal>
      )}
    </Card>
  );
}
