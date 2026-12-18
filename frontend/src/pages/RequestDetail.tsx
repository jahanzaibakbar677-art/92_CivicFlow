import { Link, useParams } from 'react-router';
import { api } from '../api/client';
import type { Attachment, Comment, DuplicateCandidate, Paged, RequestDetail, RequestLink, RequestStatus, ServiceRequest, StatusChange } from '../api/types';
import { useCan, useSession } from '../auth/store';
import { ActionForm } from '../components/ActionForm';
import { Badge, Card, Facts, Load, Page, Reveal, Table } from '../components/ui';
import { dateTime, label } from '../lib/format';
import { useCategories, useDepartments } from '../lib/names';
import { useApi, type Loadable } from '../lib/useApi';

/** Manual transitions the backend accepts; work orders drive in_progress and resolved. */
const NEXT: Partial<Record<RequestStatus, RequestStatus[]>> = {
  submitted: ['under_review', 'approved', 'rejected', 'info_requested', 'duplicate', 'cancelled'],
  under_review: ['approved', 'rejected', 'info_requested', 'duplicate', 'cancelled'],
  info_requested: ['under_review', 'rejected', 'cancelled'],
  approved: ['rejected', 'duplicate', 'cancelled'],
  resolved: ['closed'],
};

export function RequestDetailPage() {
  const { id } = useParams();
  const request = useApi<RequestDetail>(`/requests/${id}`);
  return <Load of={request}>{(r) => <Detail request={r} source={request} />}</Load>;
}

function Detail({ request: r, source }: { request: RequestDetail; source: Loadable<RequestDetail> }) {
  const can = useCan();
  const userId = useSession((s) => s.user?.id);
  const departments = useDepartments();
  const categories = useCategories();
  const base = `/requests/${r.id}`;
  const comments = useApi<Comment[]>(`${base}/comments`);
  const history = useApi<StatusChange[]>(`${base}/history`);
  const attachments = useApi<Attachment[]>(`${base}/attachments`);
  const links = useApi<RequestLink[]>(can('triage_requests') ? `${base}/links` : null);
  const others = useApi<Paged<ServiceRequest>>(can('triage_requests') ? '/requests?per_page=100&sort=created_at&order=desc' : null);
  const owner = can('submit_feedback') && r.citizen_id === userId;
  const reload = () => {
    source.reload();
    comments.reload();
    history.reload();
  };
  const next = r.work_order_id && r.status !== 'resolved' ? [] : (NEXT[r.status] ?? []);
  const settled = ['resolved', 'closed', 'rejected', 'cancelled', 'duplicate'].includes(r.status);

  return (
    <Page title={`${r.reference}: ${r.title}`} actions={<Badge value={r.status} />}>
      <Card>
        <p>{r.description}</p>
        <Facts
          items={[
            ['Category', categories.name(r.category_id)],
            ['Department', departments.name(r.department_id)],
            ['Priority', <Badge value={r.priority} />],
            ['Severity', <Badge value={r.severity} />],
            ['Address', r.address],
            ['Coordinates', r.latitude != null && r.longitude != null ? `${r.latitude}, ${r.longitude}` : '—'],
            ['Submitted', dateTime(r.created_at)],
            ['Response due', <>{dateTime(r.response_due_at)} <Badge value={r.response_sla} /></>],
            ['Resolution due', <>{dateTime(r.resolution_due_at)} <Badge value={r.resolution_sla} /></>],
            ['Resolved', dateTime(r.resolved_at)],
            ['Escalation level', r.escalation_level],
          ]}
        />
        {r.work_order_id && can('view_work_orders') && (
          <p><Link to={`/work-orders/${r.work_order_id}`}>Open work order</Link></p>
        )}
        {r.feedback && (
          <p><strong>Resident rating:</strong> {r.feedback.rating}/5 {r.feedback.comment}</p>
        )}
      </Card>

      <div className="grid">
        <div>
          {owner && r.status === 'resolved' && (
            <Card title="Is the problem fixed?">
              <ActionForm
                submit="Send response"
                success="Thank you for your feedback."
                onDone={reload}
                fields={[
                  { name: 'outcome', label: 'Outcome', type: 'select', required: true, options: [{ value: 'confirm', label: 'Yes, it is fixed' }, { value: 'reopen', label: 'No, reopen it' }] },
                  { name: 'rating', label: 'Satisfaction (1 to 5)', type: 'number', min: 1, max: 5, step: '1' },
                  { name: 'comment', label: 'Comment', type: 'textarea', maxLength: 1000, help: 'Required when reopening.' },
                ]}
                onSubmit={({ outcome, ...v }) => api.post(`${base}/resolution`, { ...v, confirmed: outcome === 'confirm' })}
              />
            </Card>
          )}

          {can('triage_requests') && !settled && (
            <Card title="Triage">
              <ActionForm
                key={r.version}
                submit="Save triage"
                onDone={reload}
                keep
                fields={[
                  { name: 'priority', label: 'Priority', type: 'select', options: ['low', 'medium', 'high', 'urgent'], value: r.priority },
                  { name: 'severity', label: 'Severity', type: 'select', options: ['minor', 'moderate', 'major', 'critical'], value: r.severity },
                  { name: 'category_id', label: 'Change category', type: 'select', options: categories.options },
                  { name: 'department_id', label: 'Assign department', type: 'select', options: departments.options },
                ]}
                onSubmit={(v) => api.post(`${base}/triage`, { ...v, version: r.version })}
              />
            </Card>
          )}

          {can('triage_requests') && next.length > 0 && (
            <Card title="Change status">
              <ActionForm
                key={r.version}
                submit="Update status"
                onDone={reload}
                fields={[
                  { name: 'status', label: 'New status', type: 'select', required: true, options: next },
                  { name: 'note', label: 'Note to resident', type: 'textarea', maxLength: 1000, help: 'Required to reject or request information.' },
                  ...(next.includes('duplicate') ? [{
                    name: 'duplicate_of',
                    label: 'Duplicate of',
                    type: 'select' as const,
                    help: 'Needed only when marking as a duplicate. Lists the 100 newest requests.',
                    options: (others.data?.data ?? []).filter((o) => o.id !== r.id && o.status !== 'duplicate').map((o) => ({ value: o.id, label: `${o.reference}: ${o.title}` })),
                  }] : []),
                ]}
                onSubmit={(v) => api.post(`${base}/status`, { ...v, version: r.version })}
              />
            </Card>
          )}

          {can('manage_work_orders') && r.status === 'approved' && !r.work_order_id && (
            <Card title="Work order">
              <Link className="button" to={`/work-orders/new?request=${r.id}`}>Create work order</Link>
            </Card>
          )}

          {owner && (r.status === 'submitted' || r.status === 'info_requested') && (
            <Card title="Edit your request">
              <ActionForm
                key={r.version}
                submit="Save changes"
                keep
                onDone={reload}
                fields={[
                  { name: 'title', label: 'Title', value: r.title, maxLength: 150 },
                  { name: 'description', label: 'Description', type: 'textarea', value: r.description, maxLength: 4000 },
                  { name: 'address', label: 'Address', value: r.address, maxLength: 300 },
                  { name: 'latitude', label: 'Latitude', type: 'number', value: r.latitude },
                  { name: 'longitude', label: 'Longitude', type: 'number', value: r.longitude },
                ]}
                onSubmit={(v) => api.patch(base, { ...v, version: r.version })}
              />
            </Card>
          )}
          {owner && ['submitted', 'under_review', 'info_requested'].includes(r.status) && (
            <ActionForm submit="Cancel request" danger confirm="Cancel this request?" onDone={reload} onSubmit={() => api.post(`${base}/cancel`, { version: r.version })} />
          )}

          {can('triage_requests') && (r.possible_duplicates.length > 0 || (links.data?.length ?? 0) > 0) && (
            <Card title="Possible duplicates and links">
              <Table<DuplicateCandidate>
                rows={r.possible_duplicates}
                rowKey={(d) => d.id}
                empty="No likely duplicates."
                columns={[
                  { head: 'Request', cell: (d) => <Link to={`/requests/${d.id}`}>{d.reference}: {d.title}</Link> },
                  { head: 'Status', cell: (d) => <Badge value={d.status} /> },
                  { head: 'Distance', cell: (d) => (d.distance_m == null ? '—' : `${Math.round(d.distance_m)} m`) },
                  {
                    head: 'Link',
                    cell: (d) => (
                      <ActionForm submit="Mark related" success="Linked." onDone={links.reload} onSubmit={() => api.post(`${base}/links`, { related_request_id: d.id, link_type: 'related' })} />
                    ),
                  },
                ]}
              />
              {links.data?.map((l) => {
                const other = l.request_id === r.id ? l.related_request_id : l.request_id;
                return <p key={other}>{label(l.link_type)}: <Link to={`/requests/${other}`}>linked request</Link></p>;
              })}
            </Card>
          )}
        </div>

        <div>
          <Card title="Comments and updates">
            <Load of={comments}>
              {(list) => (
                <ul className="timeline">
                  {list.length === 0 && <li className="muted">No comments yet.</li>}
                  {list.map((c) => (
                    <li key={c.id}>
                      <strong>{c.author_name}</strong> <span className="muted">{label(c.author_role)} · {dateTime(c.created_at)}</span>
                      {c.internal && <> <Badge value="internal" /></>}
                      <div>{c.body}</div>
                    </li>
                  ))}
                </ul>
              )}
            </Load>
            {can('comment_requests') && (
              <ActionForm
                submit="Add comment"
                success="Comment added."
                onDone={reload}
                fields={[
                  { name: 'body', label: 'Comment', type: 'textarea', required: true, maxLength: 2000 },
                  ...(can('triage_requests') ? [{ name: 'internal', label: 'Internal (hidden from the resident)', type: 'checkbox' as const }] : []),
                ]}
                onSubmit={(v) => api.post(`${base}/comments`, v)}
              />
            )}
          </Card>

          <Card title="Status history">
            <Load of={history}>
              {(list) => (
                <ul className="timeline">
                  {list.map((h) => (
                    <li key={h.id}>
                      <Badge value={h.to_status} /> <span className="muted">{dateTime(h.created_at)}</span>
                      {h.note && <div>{h.note}</div>}
                    </li>
                  ))}
                </ul>
              )}
            </Load>
          </Card>

          <Card title="Attachments">
            <Load of={attachments}>
              {(list) => (
                <Table<Attachment>
                  rows={list}
                  rowKey={(a) => a.id}
                  empty="No attachment records."
                  columns={[
                    { head: 'File', cell: (a) => a.file_name },
                    { head: 'Type', cell: (a) => a.content_type },
                    { head: 'Added', cell: (a) => dateTime(a.created_at) },
                  ]}
                />
              )}
            </Load>
            <p className="muted">The API stores attachment details only; file upload is not available.</p>
          </Card>
          {can('comment_requests') && can('triage_requests') && (
            <Reveal title="Record an attachment reference">
              <ActionForm
                submit="Add record"
                onDone={attachments.reload}
                fields={[
                  { name: 'file_name', label: 'File name', required: true },
                  { name: 'content_type', label: 'Content type', required: true, value: 'image/jpeg' },
                  { name: 'size_bytes', label: 'Size in bytes', type: 'number', required: true, min: 1, step: '1' },
                  { name: 'storage_key', label: 'External storage key', required: true },
                ]}
                onSubmit={(v) => api.post(`${base}/attachments`, v)}
              />
            </Reveal>
          )}
        </div>
      </div>
    </Page>
  );
}
