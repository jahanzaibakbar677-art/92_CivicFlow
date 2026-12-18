import { useState } from 'react';
import { api, withQuery } from '../api/client';
import type { BudgetLine, Expenditure } from '../api/types';
import { useCan, useSession } from '../auth/store';
import { ActionForm } from '../components/ActionForm';
import { Card, Load, Page, PagedTable, Reveal, Select, Table } from '../components/ui';
import { label, money, percent } from '../lib/format';
import { useDepartments } from '../lib/names';
import { useApi } from '../lib/useApi';

const CATEGORIES = ['material', 'labor', 'equipment', 'contractor', 'other'] as const;

export function BudgetTable({ lines }: { lines: BudgetLine[] }) {
  return (
    <Table<BudgetLine>
      rows={lines}
      rowKey={(b) => b.department_id}
      empty="No budget set for this year."
      columns={[
        { head: 'Department', cell: (b) => b.department_name },
        { head: 'Allocated', cell: (b) => money(b.allocated_cents) },
        { head: 'Spent', cell: (b) => money(b.spent_cents) },
        { head: 'Committed', cell: (b) => money(b.committed_cents) },
        { head: 'Remaining', cell: (b) => money(b.remaining_cents) },
        { head: 'Used', cell: (b) => percent(b.utilization_percent) },
      ]}
    />
  );
}

export function Finance() {
  const can = useCan();
  const departments = useDepartments();
  const own = useSession((s) => s.user?.department_id);
  const [year, setYear] = useState(new Date().getFullYear());
  const [category, setCategory] = useState('');
  const [version, setVersion] = useState(0);
  const budgets = useApi<BudgetLine[]>(withQuery('/budgets', { fiscal_year: year }));
  const reload = () => {
    budgets.reload();
    setVersion((v) => v + 1);
  };
  return (
    <Page
      title="Budgets and costs"
      actions={
        <label>
          Fiscal year
          <input type="number" value={year} onChange={(e) => setYear(Number(e.target.value))} />
        </label>
      }
    >
      <Card title="Department budgets">
        <Load of={budgets}>{(lines) => <BudgetTable lines={lines} />}</Load>
        {can('manage_budgets') && (
          <Reveal title="Set a budget">
            <ActionForm
              submit="Save budget"
              onDone={reload}
              fields={[
                { name: 'department_id', label: 'Department', type: 'select', required: true, options: departments.options },
                { name: 'fiscal_year', label: 'Fiscal year', type: 'number', required: true, value: year, step: '1' },
                { name: 'allocated_cents', label: 'Allocation', type: 'money', required: true, min: 0 },
              ]}
              onSubmit={(v) => api.put('/budgets', v)}
            />
          </Reveal>
        )}
      </Card>
      <Card title="Expenditures">
        <Select label="Category" value={category} onChange={setCategory} options={CATEGORIES} />
        <PagedTable<Expenditure>
          path="/expenditures"
          query={{ fiscal_year: year, category }}
          reloadKey={version}
          rowKey={(e) => e.id}
          empty="No expenditure recorded."
          columns={[
            { head: 'Date', cell: (e) => e.incurred_on },
            { head: 'Department', cell: (e) => departments.name(e.department_id) },
            { head: 'Category', cell: (e) => label(e.category) },
            { head: 'Description', cell: (e) => e.description },
            { head: 'Amount', cell: (e) => money(e.amount_cents) },
          ]}
        />
        {can('record_expenditure') && (
          <Reveal title="Record expenditure">
            <ActionForm
              submit="Record"
              onDone={reload}
              fields={[
                { name: 'department_id', label: 'Department', type: 'select', required: true, options: departments.options, value: own },
                { name: 'category', label: 'Category', type: 'select', required: true, options: CATEGORIES },
                { name: 'amount_cents', label: 'Amount', type: 'money', required: true, min: 0.01 },
                { name: 'description', label: 'Description', required: true },
                { name: 'incurred_on', label: 'Date', type: 'date' },
              ]}
              onSubmit={(v) => api.post('/expenditures', v)}
            />
          </Reveal>
        )}
      </Card>
    </Page>
  );
}
