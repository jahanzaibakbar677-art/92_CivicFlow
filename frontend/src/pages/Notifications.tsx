import { useState } from 'react';
import { Link } from 'react-router';
import { api } from '../api/client';
import type { DepartmentUpdate, Notification } from '../api/types';
import { useCan, useSession } from '../auth/store';
import { ActionForm } from '../components/ActionForm';
import { Badge, Card, Page, PagedTable, Reveal } from '../components/ui';
import { dateTime } from '../lib/format';
import { useDepartments } from '../lib/names';

export function Notifications() {
  const can = useCan();
  const departments = useDepartments();
  const own = useSession((s) => s.user?.department_id);
  const [version, setVersion] = useState(0);
  const reload = () => setVersion((v) => v + 1);
  return (
    <Page title="Notifications" actions={<ActionForm submit="Mark all read" success="Done." onDone={reload} onSubmit={() => api.post('/notifications/read-all')} />}>
      <Card>
        <PagedTable<Notification>
          path="/notifications"
          reloadKey={version}
          rowKey={(n) => n.id}
          empty="You have no notifications."
          columns={[
            { head: 'Notification', cell: (n) => <><strong>{n.title}</strong> {!n.read_at && <Badge value="new" />}<div>{n.body}</div></> },
            { head: 'When', cell: (n) => dateTime(n.created_at) },
            { head: 'Request', cell: (n) => (n.request_id ? <Link to={`/requests/${n.request_id}`}>Open</Link> : '—') },
            { head: 'Read', cell: (n) => (n.read_at ? 'Yes' : <ActionForm submit="Mark read" onDone={reload} onSubmit={() => api.post(`/notifications/${n.id}/read`)} />) },
          ]}
        />
      </Card>
      <Card title="Department announcements">
        <PagedTable<DepartmentUpdate>
          path="/department-updates"
          reloadKey={version}
          rowKey={(u) => u.id}
          empty="No announcements."
          columns={[
            { head: 'Announcement', cell: (u) => <><strong>{u.title}</strong><div>{u.body}</div></> },
            { head: 'Department', cell: (u) => departments.name(u.department_id) },
            { head: 'Published', cell: (u) => dateTime(u.created_at) },
          ]}
        />
        {can('publish_updates') && (
          <Reveal title="Publish an announcement">
            <ActionForm
              submit="Publish"
              onDone={reload}
              fields={[
                { name: 'department_id', label: 'Department', type: 'select', required: true, options: departments.options, value: own },
                { name: 'title', label: 'Title', required: true },
                { name: 'body', label: 'Message', type: 'textarea', required: true },
              ]}
              onSubmit={(v) => api.post('/department-updates', v)}
            />
          </Reveal>
        )}
      </Card>
    </Page>
  );
}
