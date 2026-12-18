import { useState } from 'react';
import type { AuditEntry } from '../api/types';
import { Card, Page, PagedTable, Select } from '../components/ui';
import { dateTime } from '../lib/format';
import { useStaff } from '../lib/names';

export const auditColumns = (actor: (id?: string | null) => string) => [
  { head: 'When', cell: (a: AuditEntry) => dateTime(a.created_at) },
  { head: 'Action', cell: (a: AuditEntry) => a.action },
  { head: 'Record', cell: (a: AuditEntry) => a.entity_type.replace(/_/g, ' ') },
  { head: 'By', cell: (a: AuditEntry) => actor(a.actor_id) },
];

export function Audit() {
  const staff = useStaff();
  const [entity, setEntity] = useState('');
  const [action, setAction] = useState('');
  return (
    <Page title="Audit history">
      <Card>
        <div className="row">
          <Select label="Record type" value={entity} onChange={setEntity} options={['service_request', 'work_order', 'user', 'municipality', 'department', 'budget']} />
          <label>
            Action (exact)
            <input value={action} onChange={(e) => setAction(e.target.value)} placeholder="request.triaged" />
          </label>
        </div>
      </Card>
      <Card>
        <PagedTable<AuditEntry>
          path="/audit-logs"
          query={{ entity_type: entity, action }}
          rowKey={(a) => a.id}
          empty="No audit entries."
          columns={[...auditColumns(staff.name), { head: 'Details', cell: (a) => <details><summary>View</summary><code>{JSON.stringify(a.details)}</code></details> }]}
        />
      </Card>
    </Page>
  );
}
