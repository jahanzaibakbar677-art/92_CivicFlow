import { useState } from 'react';
import { Link, useParams } from 'react-router';
import { api } from '../api/client';
import type { Inspection, InspectionDetail } from '../api/types';
import { useCan, useSession } from '../auth/store';
import { ActionForm } from '../components/ActionForm';
import type { Field } from '../components/formValues';
import { Badge, Card, Facts, Load, Page, PagedTable, Select, Table } from '../components/ui';
import { dateTime, label } from '../lib/format';
import { useStaff } from '../lib/names';
import { useApi } from '../lib/useApi';

export function Inspections() {
  const [status, setStatus] = useState('');
  return (
    <Page title="Inspections">
      <Card>
        <Select label="Status" value={status} onChange={setStatus} options={['scheduled', 'passed', 'failed', 'cancelled']} />
      </Card>
      <Card>
        <PagedTable<Inspection>
          path="/inspections"
          query={{ status }}
          rowKey={(i) => i.id}
          empty="No inspections."
          columns={[
            { head: 'Scheduled', cell: (i) => <Link to={`/inspections/${i.id}`}>{dateTime(i.scheduled_at)}</Link> },
            { head: 'Status', cell: (i) => <Badge value={i.status} /> },
            { head: 'Work order', cell: (i) => <Link to={`/work-orders/${i.work_order_id}`}>Open</Link> },
            { head: 'Summary', cell: (i) => i.summary ?? '—' },
          ]}
        />
      </Card>
    </Page>
  );
}

export function InspectionDetailPage() {
  const { id } = useParams();
  const can = useCan();
  const userId = useSession((s) => s.user?.id);
  const staff = useStaff();
  const inspection = useApi<InspectionDetail>(`/inspections/${id}`);
  return (
    <Load of={inspection}>
      {(i) => {
        const open = i.status === 'scheduled';
        const fields: Field[] = [
          ...i.items.flatMap((item): Field[] => [
            {
              name: `result:${item.id}`,
              label: `${item.label}${item.required ? '' : ' (optional)'}`,
              type: 'select',
              required: true,
              options: item.required ? ['pass', 'fail'] : ['pass', 'fail', 'not_applicable'],
            },
            { name: `note:${item.id}`, label: `Note for "${item.label}"` },
          ]),
          { name: 'summary', label: 'Summary', type: 'textarea', required: true },
          { name: 'defect', label: 'Defect found (optional)', type: 'textarea', help: 'Recording a defect fails the inspection.' },
          { name: 'severity', label: 'Defect severity', type: 'select', options: ['minor', 'moderate', 'major', 'critical'], value: 'moderate' },
        ];
        return (
          <Page title="Inspection" actions={<Badge value={i.status} />}>
            <Card>
              <Facts
                items={[
                  ['Work order', <Link to={`/work-orders/${i.work_order_id}`}>Open work order</Link>],
                  ['Scheduled', dateTime(i.scheduled_at)],
                  ['Completed', dateTime(i.completed_at)],
                  ['Inspector', i.inspector_id === userId ? 'You' : staff.name(i.inspector_id)],
                  ['Summary', i.summary ?? '—'],
                ]}
              />
            </Card>
            {open && can('perform_inspections') ? (
              <Card title="Record results">
                <ActionForm
                  submit="Submit results"
                  fields={fields}
                  success="Results recorded."
                  onDone={inspection.reload}
                  onSubmit={(v) =>
                    api.post(`/inspections/${i.id}/results`, {
                      summary: v.summary,
                      items: i.items.map((item) => ({ item_id: item.id, result: v[`result:${item.id}`], note: v[`note:${item.id}`] })),
                      defects: v.defect ? [{ description: v.defect, severity: v.severity ?? 'moderate' }] : [],
                    })
                  }
                />
              </Card>
            ) : (
              <Card title="Checklist">
                <Table
                  rows={i.items}
                  rowKey={(x) => x.id}
                  columns={[
                    { head: 'Item', cell: (x) => x.label },
                    { head: 'Required', cell: (x) => (x.required ? 'Yes' : 'No') },
                    { head: 'Result', cell: (x) => <Badge value={x.result} /> },
                    { head: 'Note', cell: (x) => x.note ?? '—' },
                  ]}
                />
              </Card>
            )}
            {i.defects.length > 0 && (
              <Card title="Defects">
                <Table
                  rows={i.defects}
                  rowKey={(d) => d.id}
                  columns={[
                    { head: 'Defect', cell: (d) => d.description },
                    { head: 'Severity', cell: (d) => <Badge value={d.severity} /> },
                    { head: 'State', cell: (d) => label(d.status) },
                  ]}
                />
              </Card>
            )}
            {open && can('schedule_inspections') && (
              <ActionForm submit="Cancel inspection" danger confirm="Cancel this inspection?" onDone={inspection.reload} onSubmit={() => api.post(`/inspections/${i.id}/cancel`)} />
            )}
          </Page>
        );
      }}
    </Load>
  );
}
