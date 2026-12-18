import { useState } from 'react';
import { api } from '../api/client';
import type { Booking, Equipment, Maintenance, Material } from '../api/types';
import { useCan, useSession } from '../auth/store';
import { ActionForm } from '../components/ActionForm';
import { Badge, Card, Load, Page, PagedTable, Reveal, Select, Table } from '../components/ui';
import { dateTime, money } from '../lib/format';
import { useDepartments } from '../lib/names';
import { useApi } from '../lib/useApi';

export function Resources() {
  const can = useCan();
  const departments = useDepartments();
  const own = useSession((s) => s.user?.department_id);
  const [status, setStatus] = useState('');
  const [selected, setSelected] = useState<Equipment>();
  const [version, setVersion] = useState(0);
  const reload = () => setVersion((v) => v + 1);
  return (
    <Page title="Equipment and materials">
      <Card title="Equipment">
        <Select label="Status" value={status} onChange={setStatus} options={['available', 'maintenance', 'retired']} />
        <PagedTable<Equipment>
          path="/equipment"
          query={{ status }}
          reloadKey={version}
          rowKey={(e) => e.id}
          empty="No equipment."
          columns={[
            { head: 'Tag', cell: (e) => e.asset_tag },
            { head: 'Name', cell: (e) => e.name },
            { head: 'Kind', cell: (e) => e.kind },
            { head: 'Department', cell: (e) => departments.name(e.department_id) },
            { head: 'Status', cell: (e) => <Badge value={e.status} /> },
            { head: 'Records', cell: (e) => <button type="button" className="secondary" onClick={() => setSelected(e)}>View</button> },
          ]}
        />
        {can('manage_resources') && (
          <Reveal title="Add equipment">
            <ActionForm
              submit="Add equipment"
              onDone={reload}
              fields={[
                { name: 'asset_tag', label: 'Asset tag', required: true },
                { name: 'name', label: 'Name', required: true },
                { name: 'kind', label: 'Kind', required: true },
                { name: 'department_id', label: 'Department', type: 'select', required: true, options: departments.options, value: own },
              ]}
              onSubmit={(v) => api.post('/equipment', v)}
            />
          </Reveal>
        )}
      </Card>
      {selected && <EquipmentRecords key={selected.id} item={selected} onChange={reload} />}
      <Card title="Materials">
        <PagedTable<Material>
          path="/materials"
          reloadKey={version}
          rowKey={(m) => m.id}
          empty="No materials."
          columns={[
            { head: 'SKU', cell: (m) => m.sku },
            { head: 'Name', cell: (m) => m.name },
            { head: 'Stock', cell: (m) => `${m.stock_quantity} ${m.unit}` },
            { head: 'Unit cost', cell: (m) => money(m.unit_cost_cents) },
            ...(can('manage_resources')
              ? [{
                  head: 'Update',
                  cell: (m: Material) => (
                    <Reveal title="Restock or reprice">
                      <ActionForm
                        submit="Update"
                        onDone={reload}
                        fields={[
                          { name: 'restock_quantity', label: 'Add to stock', type: 'number', step: '1', min: 1 },
                          { name: 'unit_cost_cents', label: 'New unit cost', type: 'money', min: 0 },
                        ]}
                        onSubmit={(v) => api.patch(`/materials/${m.id}`, v)}
                      />
                    </Reveal>
                  ),
                }]
              : []),
          ]}
        />
        {can('manage_resources') && (
          <Reveal title="Add material">
            <ActionForm
              submit="Add material"
              onDone={reload}
              fields={[
                { name: 'sku', label: 'SKU', required: true },
                { name: 'name', label: 'Name', required: true },
                { name: 'unit', label: 'Unit', required: true },
                { name: 'unit_cost_cents', label: 'Unit cost', type: 'money', required: true, min: 0 },
                { name: 'stock_quantity', label: 'Opening stock', type: 'number', required: true, min: 0, step: '1' },
              ]}
              onSubmit={(v) => api.post('/materials', v)}
            />
          </Reveal>
        )}
      </Card>
    </Page>
  );
}

function EquipmentRecords({ item, onChange }: { item: Equipment; onChange: () => void }) {
  const can = useCan();
  const bookings = useApi<Booking[]>(`/equipment/${item.id}/bookings`);
  const maintenance = useApi<Maintenance[]>(`/equipment/${item.id}/maintenance`);
  return (
    <Card title={`${item.asset_tag}: bookings and maintenance`}>
      <div className="grid">
        <Load of={bookings}>
          {(list) => (
            <Table<Booking>
              rows={list}
              rowKey={(b) => b.id}
              empty="No bookings."
              columns={[
                { head: 'From', cell: (b) => dateTime(b.starts_at) },
                { head: 'To', cell: (b) => dateTime(b.ends_at) },
              ]}
            />
          )}
        </Load>
        <Load of={maintenance}>
          {(list) => (
            <Table<Maintenance>
              rows={list}
              rowKey={(m) => m.id}
              empty="No maintenance records."
              columns={[
                { head: 'Date', cell: (m) => m.performed_on },
                { head: 'Work', cell: (m) => m.description },
                { head: 'Cost', cell: (m) => money(m.cost_cents) },
              ]}
            />
          )}
        </Load>
      </div>
      {can('manage_resources') && (
        <>
          <Reveal title="Change status">
            <ActionForm
              submit="Save status"
              keep
              onDone={onChange}
              fields={[{ name: 'status', label: 'Status', type: 'select', required: true, options: ['available', 'maintenance', 'retired'], value: item.status }]}
              onSubmit={(v) => api.patch(`/equipment/${item.id}`, v)}
            />
          </Reveal>
          <Reveal title="Log maintenance">
            <ActionForm
              submit="Log maintenance"
              onDone={maintenance.reload}
              fields={[
                { name: 'performed_on', label: 'Date', type: 'date', required: true },
                { name: 'description', label: 'Work done', required: true },
                { name: 'cost_cents', label: 'Cost', type: 'money', required: true, min: 0 },
              ]}
              onSubmit={(v) => api.post(`/equipment/${item.id}/maintenance`, v)}
            />
          </Reveal>
        </>
      )}
    </Card>
  );
}
