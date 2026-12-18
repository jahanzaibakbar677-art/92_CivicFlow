import { useState } from 'react';
import { Link, useParams } from 'react-router';
import { api, withQuery } from '../api/client';
import type { Assignment, Crew, StaffDetail, StaffMember, Workload } from '../api/types';
import { useCan, useSession } from '../auth/store';
import { ActionForm } from '../components/ActionForm';
import { Badge, Card, Facts, Load, Page, PagedTable, Reveal, Select, Table } from '../components/ui';
import { dateTime, label, money } from '../lib/format';
import { useDepartments, useStaff } from '../lib/names';
import { useApi } from '../lib/useApi';

const DAYS = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'];

export function Workforce() {
  const can = useCan();
  const departments = useDepartments();
  const staff = useStaff();
  const own = useSession((s) => s.user?.department_id);
  const crews = useApi<Crew[]>('/crews');
  const workload = useApi<Workload[]>('/workload');
  const [role, setRole] = useState('');
  const [skill, setSkill] = useState('');
  return (
    <Page title="Workforce">
      <Card title="Staff">
        <div className="row">
          <Select label="Role" value={role} onChange={setRole} options={['municipal_admin', 'department_manager', 'dispatcher', 'field_worker', 'inspector', 'auditor']} />
          <label>
            Skill
            <input value={skill} onChange={(e) => setSkill(e.target.value)} />
          </label>
        </div>
        <PagedTable<StaffMember>
          path="/staff"
          query={{ role, skill }}
          rowKey={(s) => s.id}
          columns={[
            { head: 'Name', cell: (s) => <Link to={`/staff/${s.id}`}>{s.full_name}</Link> },
            { head: 'Role', cell: (s) => label(s.role) },
            { head: 'Department', cell: (s) => departments.name(s.department_id) },
            { head: 'Skills', cell: (s) => s.skills.join(', ') || '—' },
            { head: 'Status', cell: (s) => <Badge value={s.status} /> },
          ]}
        />
      </Card>

      <div className="grid">
        <Card title="Crews">
          <Load of={crews}>
            {(list) => (
              <>
                {list.length === 0 && <p className="empty">No crews.</p>}
                {list.map((c) => (
                  <div key={c.id}>
                    <p>
                      <strong>{c.name}</strong> <span className="muted">{departments.name(c.department_id)}</span>
                      <br />
                      {c.member_ids.map((id) => `${staff.name(id)}${id === c.lead_user_id ? ' (lead)' : ''}`).join(', ') || 'No members'}
                    </p>
                    {can('manage_workforce') && (
                      <Reveal title={`Edit members of ${c.name}`}>
                        <ActionForm
                          submit="Save members"
                          keep
                          onDone={crews.reload}
                          fields={[
                            { name: 'member_ids', label: 'Members', type: 'multi', options: staff.options('field_worker', c.department_id), value: c.member_ids },
                            { name: 'lead_user_id', label: 'Lead', type: 'select', options: staff.options('field_worker', c.department_id), value: c.lead_user_id },
                          ]}
                          onSubmit={(v) => api.put(`/crews/${c.id}/members`, v)}
                        />
                      </Reveal>
                    )}
                  </div>
                ))}
              </>
            )}
          </Load>
          {can('manage_workforce') && (
            <Reveal title="New crew">
              <ActionForm
                submit="Create crew"
                onDone={crews.reload}
                fields={[
                  { name: 'name', label: 'Name', required: true },
                  { name: 'department_id', label: 'Department', type: 'select', required: true, options: departments.options, value: own },
                ]}
                onSubmit={(v) => api.post('/crews', v)}
              />
            </Reveal>
          )}
        </Card>

        <Card title="Workload (next 7 days)">
          <Load of={workload}>
            {(list) => (
              <Table<Workload>
                rows={list}
                rowKey={(w) => w.user_id}
                columns={[
                  { head: 'Worker', cell: (w) => w.full_name },
                  { head: 'Open tasks', cell: (w) => w.open_tasks },
                  { head: 'Booked', cell: (w) => `${Math.round(w.scheduled_hours_next_7_days * 10) / 10} of ${w.weekly_capacity_hours} h` },
                ]}
              />
            )}
          </Load>
        </Card>
      </div>

      {can('view_work_orders') && (
        <Card title="Assignment schedule">
          <PagedTable<Assignment>
            path="/assignments"
            rowKey={(a) => a.id}
            empty="No assignments."
            columns={[
              { head: 'Assigned', cell: (a) => (a.crew_id ? (crews.data?.find((c) => c.id === a.crew_id)?.name ?? 'Crew') : staff.name(a.user_id)) },
              { head: 'From', cell: (a) => dateTime(a.starts_at) },
              { head: 'To', cell: (a) => dateTime(a.ends_at) },
              { head: 'State', cell: (a) => <Badge value={a.status} /> },
              { head: 'Work order', cell: (a) => <Link to={`/work-orders/${a.work_order_id}`}>Open</Link> },
            ]}
          />
        </Card>
      )}
    </Page>
  );
}

export function StaffDetailPage() {
  const { id } = useParams();
  const can = useCan();
  const departments = useDepartments();
  const detail = useApi<StaffDetail>(`/staff/${id}`);
  const assignments = useApi<{ data: Assignment[] }>(can('view_work_orders') ? withQuery('/assignments', { user_id: id, per_page: 50 }) : null);
  return (
    <Load of={detail}>
      {(s) => (
        <Page title={s.full_name} actions={<Badge value={s.status} />}>
          <Card>
            <Facts
              items={[
                ['Email', s.email],
                ['Role', label(s.role)],
                ['Department', departments.name(s.department_id)],
                ['Job title', s.job_title || '—'],
                ['Skills', s.skills.join(', ') || '—'],
                ['Weekly capacity', `${s.weekly_capacity_hours} h`],
                ...(can('view_finance') ? [['Hourly rate', money(s.hourly_rate_cents)] as [string, string]] : []),
              ]}
            />
          </Card>
          <div className="grid">
            <Card title="Shifts and time off">
              {s.shifts.length === 0 && <p className="muted">No shifts defined: bookable at any time.</p>}
              {s.shifts.map((x) => (
                <div key={`${x.weekday}-${x.start_time}`}>{DAYS[x.weekday - 1]}: {x.start_time.slice(0, 5)} to {x.end_time.slice(0, 5)}</div>
              ))}
              {s.upcoming_time_off.map((t) => (
                <p key={t.id}>Off {dateTime(t.starts_at)} to {dateTime(t.ends_at)}: {t.reason}</p>
              ))}
              {assignments.data?.data.map((a) => (
                <p key={a.id}><Link to={`/work-orders/${a.work_order_id}`}>Assignment</Link> {dateTime(a.starts_at)} <Badge value={a.status} /></p>
              ))}
            </Card>
            {can('manage_workforce') && (
              <Card title="Manage">
                <Reveal title="Profile">
                  <ActionForm
                    submit="Save profile"
                    keep
                    onDone={detail.reload}
                    fields={[
                      { name: 'job_title', label: 'Job title', required: true, value: s.job_title },
                      { name: 'hourly_rate_cents', label: 'Hourly rate', type: 'money', required: true, min: 0, value: s.hourly_rate_cents },
                      { name: 'weekly_capacity_hours', label: 'Weekly capacity (hours)', type: 'number', required: true, min: 1, max: 84, value: s.weekly_capacity_hours },
                      { name: 'skills', label: 'Skills (comma separated)', value: s.skills.join(', ') },
                    ]}
                    onSubmit={(v) => api.put(`/staff/${s.id}/profile`, { ...v, skills: String(v.skills ?? '').split(',').map((x) => x.trim()).filter(Boolean) })}
                  />
                </Reveal>
                <Reveal title="Weekly shifts">
                  <ActionForm
                    submit="Replace shifts"
                    keep
                    onDone={detail.reload}
                    fields={[
                      { name: 'days', label: 'Working days', type: 'multi', options: DAYS.map((d, i) => ({ value: String(i + 1), label: d })), value: s.shifts.map((x) => String(x.weekday)) },
                      { name: 'start_time', label: 'Start', type: 'time', required: true, value: s.shifts[0]?.start_time.slice(0, 5) ?? '09:00' },
                      { name: 'end_time', label: 'End', type: 'time', required: true, value: s.shifts[0]?.end_time.slice(0, 5) ?? '17:00' },
                    ]}
                    onSubmit={(v) =>
                      api.put(`/staff/${s.id}/shifts`, {
                        shifts: (v.days as string[]).map((d) => ({ weekday: Number(d), start_time: `${v.start_time}:00`, end_time: `${v.end_time}:00` })),
                      })
                    }
                  />
                </Reveal>
                <Reveal title="Time off">
                  <ActionForm
                    submit="Add time off"
                    onDone={detail.reload}
                    fields={[
                      { name: 'starts_at', label: 'From', type: 'datetime', required: true },
                      { name: 'ends_at', label: 'To', type: 'datetime', required: true },
                      { name: 'reason', label: 'Reason', required: true },
                    ]}
                    onSubmit={(v) => api.post(`/staff/${s.id}/time-off`, v)}
                  />
                </Reveal>
              </Card>
            )}
          </div>
        </Page>
      )}
    </Load>
  );
}
