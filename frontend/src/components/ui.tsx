import { useState, type ReactNode } from 'react';
import { Link } from 'react-router';
import { describeDetails, withQuery, type ApiError, type Query } from '../api/client';
import type { Paged } from '../api/types';
import { label } from '../lib/format';
import { useApi, type Loadable } from '../lib/useApi';

export function Page({ title, actions, children }: { title: string; actions?: ReactNode; children: ReactNode }) {
  return (
    <>
      <header className="page-head">
        <h1>{title}</h1>
        <div className="row">{actions}</div>
      </header>
      {children}
    </>
  );
}

export function Card({ title, actions, children }: { title?: string; actions?: ReactNode; children: ReactNode }) {
  return (
    <section className="card">
      {(title || actions) && (
        <div className="card-head">
          <h2>{title}</h2>
          <div className="row">{actions}</div>
        </div>
      )}
      {children}
    </section>
  );
}

export function ErrorBox({ error, onRetry }: { error: ApiError; onRetry?: () => void }) {
  return (
    <div className="alert error" role="alert">
      <strong>{error.message}</strong>
      {describeDetails(error.details).map((line) => (
        <div key={line}>{line}</div>
      ))}
      {onRetry && (
        <button type="button" className="secondary" onClick={onRetry}>
          Retry
        </button>
      )}
    </div>
  );
}

/** Loading and error states; renders children only once data exists. */
export function Load<T>({ of, children }: { of: Loadable<T>; children: (data: T) => ReactNode }) {
  if (of.error) return <ErrorBox error={of.error} onRetry={of.reload} />;
  if (of.data === undefined) return <p className="muted">Loading…</p>;
  return <>{children(of.data)}</>;
}

export interface Column<T> {
  head: string;
  cell: (row: T) => ReactNode;
}

export function Table<T>({ rows, columns, rowKey, empty = 'Nothing to show yet.' }: {
  rows: T[];
  columns: Column<T>[];
  rowKey: (row: T) => string | number;
  empty?: string;
}) {
  if (!rows.length) return <p className="empty">{empty}</p>;
  return (
    <div className="table-wrap">
      <table>
        <thead>
          <tr>
            {columns.map((c) => (
              <th key={c.head}>{c.head}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => (
            <tr key={rowKey(row)}>
              {columns.map((c) => (
                <td key={c.head} data-label={c.head}>
                  {c.cell(row)}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** A server-paginated table. `query` holds the filters; changing them returns to page 1. */
export function PagedTable<T>({ path, query, reloadKey = 0, ...table }: {
  path: string;
  query?: Query;
  reloadKey?: number;
  columns: Column<T>[];
  rowKey: (row: T) => string | number;
  empty?: string;
}) {
  const filters = JSON.stringify([query, reloadKey]);
  const [state, setState] = useState({ filters, page: 1 });
  const page = state.filters === filters ? state.page : 1;
  // The fragment is never sent; it only makes a new key so the table refetches.
  const result = useApi<Paged<T>>(`${withQuery(path, { ...query, page, per_page: 20 })}#${reloadKey}`);
  return (
    <Load of={result}>
      {({ data, pagination }) => (
        <>
          <Table rows={data} {...table} />
          <div className="pager">
            <span className="muted">
              {pagination.total} record{pagination.total === 1 ? '' : 's'}
            </span>
            <button type="button" className="secondary" disabled={page <= 1} onClick={() => setState({ filters, page: page - 1 })}>
              Previous
            </button>
            <span>
              Page {page} of {Math.max(pagination.total_pages, 1)}
            </span>
            <button type="button" className="secondary" disabled={page >= pagination.total_pages} onClick={() => setState({ filters, page: page + 1 })}>
              Next
            </button>
          </div>
        </>
      )}
    </Load>
  );
}

export const Badge = ({ value }: { value: string }) => <span className={`badge b-${value}`}>{label(value)}</span>;

export const Stat = ({ title, value, to }: { title: string; value: ReactNode; to?: string }) => {
  const body = (
    <>
      <div className="stat-value">{value}</div>
      <div className="muted">{title}</div>
    </>
  );
  return to ? (
    <Link className="stat" to={to}>
      {body}
    </Link>
  ) : (
    <div className="stat">{body}</div>
  );
};

export function Facts({ items }: { items: [string, ReactNode][] }) {
  return (
    <dl className="facts">
      {items.map(([term, value]) => (
        <div key={term}>
          <dt>{term}</dt>
          <dd>{value}</dd>
        </div>
      ))}
    </dl>
  );
}

/** A collapsed form that opens on demand. */
export function Reveal({ title, children }: { title: string; children: ReactNode }) {
  return (
    <details className="reveal">
      <summary>{title}</summary>
      <div>{children}</div>
    </details>
  );
}

export function Select({ label: text, value, onChange, options, all = 'All' }: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  options: readonly (string | { value: string; label: string })[];
  all?: string | null;
}) {
  return (
    <label>
      {text}
      <select value={value} onChange={(e) => onChange(e.target.value)}>
        {all !== null && <option value="">{all}</option>}
        {options.map((o) => {
          const option = typeof o === 'string' ? { value: o, label: label(o) } : o;
          return (
            <option key={option.value} value={option.value}>
              {option.label}
            </option>
          );
        })}
      </select>
    </label>
  );
}
