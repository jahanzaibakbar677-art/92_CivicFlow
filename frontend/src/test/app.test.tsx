import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { MemoryRouter, Route, Routes } from 'react-router';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { api, ApiError, describeDetails, withQuery } from '../api/client';
import type { User } from '../api/types';
import { RequireAuth, RequirePermission } from '../auth/guards';
import { useSession } from '../auth/store';
import { ActionForm } from '../components/ActionForm';
import { initial, toValues, type Field } from '../components/formValues';
import { PagedTable } from '../components/ui';
import { navFor } from '../lib/nav';

const user = (role: User['role']) => ({ id: 'u1', role, full_name: 'Test', email: 't@example.com', status: 'active', created_at: '' }) as User;
const json = (status: number, body: unknown) => new Response(JSON.stringify(body), { status });
const mockFetch = (...responses: Response[]) => {
  const fetch = vi.fn<typeof globalThis.fetch>();
  responses.forEach((r) => fetch.mockResolvedValueOnce(r));
  vi.stubGlobal('fetch', fetch);
  return fetch;
};
const sent = (fetch: ReturnType<typeof mockFetch>, call = 0) => fetch.mock.calls[call]![1]!.headers as Record<string, string>;

beforeEach(() => useSession.getState().clear());
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

describe('API client', () => {
  it('sends the bearer token, and the tenant header only for platform administrators', async () => {
    const fetch = mockFetch(json(200, {}), json(200, {}));
    useSession.getState().signIn('abc', user('dispatcher'));
    useSession.getState().setMunicipality('m1');
    await api.get('/requests');
    expect(sent(fetch).Authorization).toBe('Bearer abc');
    expect(sent(fetch)['X-Municipality-Id']).toBeUndefined();

    useSession.getState().signIn('def', user('platform_admin'));
    useSession.getState().setMunicipality('m1');
    await api.get('/requests');
    expect(sent(fetch, 1)['X-Municipality-Id']).toBe('m1');
  });

  it('ends the session on 401 and maps the error envelope', async () => {
    mockFetch(json(401, { error: { code: 'unauthorized', message: 'token expired' } }));
    useSession.getState().signIn('abc', user('citizen'));
    await expect(api.get('/auth/me')).rejects.toMatchObject({ status: 401, code: 'unauthorized', message: 'token expired' });
    expect(useSession.getState().token).toBeNull();
  });

  it('reports an unreachable server instead of substituting data', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('failed')));
    await expect(api.get('/requests')).rejects.toMatchObject({ code: 'network_error' });
  });

  it('builds query strings without blank values and describes validation details', () => {
    expect(withQuery('/requests', { q: '', status: 'submitted', page: 2, overdue: undefined })).toBe('/requests?status=submitted&page=2');
    expect(describeDetails({ full_name: [{ code: 'length' }] })).toEqual(['full name: length']);
  });
});

describe('form values', () => {
  const fields: Field[] = [
    { name: 'cost', label: 'Cost', type: 'money' },
    { name: 'count', label: 'Count', type: 'number' },
    { name: 'note', label: 'Note' },
    { name: 'flag', label: 'Flag', type: 'checkbox' },
    { name: 'at', label: 'At', type: 'datetime' },
  ];

  it('converts to API units and omits blank optional fields', () => {
    const out = toValues(fields, { cost: '12.34', count: '5', note: '  ', flag: false, at: '' });
    expect(out).toEqual({ cost: 1234, count: 5, flag: false });
  });

  it('round-trips money and timestamps', () => {
    expect(initial({ name: 'c', label: 'C', type: 'money', value: 2505 })).toBe('25.05');
    const iso = '2026-03-01T09:30:00.000Z';
    const local = initial({ name: 'a', label: 'A', type: 'datetime', value: iso }) as string;
    expect(toValues([{ name: 'a', label: 'A', type: 'datetime' }], { a: local }).a).toBe(iso);
  });

  it('shows server errors and refetches after a stale version', async () => {
    const onDone = vi.fn();
    render(<ActionForm submit="Save" onDone={onDone} onSubmit={() => Promise.reject(new ApiError(409, 'stale_version', 'changed by someone else'))} />);
    fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    expect((await screen.findByRole('alert')).textContent).toContain('changed by someone else');
    expect(onDone).toHaveBeenCalledOnce();
  });
});

describe('access control (presentation)', () => {
  it('redirects to login without a session', () => {
    render(
      <MemoryRouter initialEntries={['/secret']}>
        <Routes>
          <Route path="/login" element={<p>login page</p>} />
          <Route element={<RequireAuth />}>
            <Route path="/secret" element={<p>secret</p>} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );
    expect(screen.getByText('login page')).toBeTruthy();
  });

  it('blocks a page the role has no permission for', () => {
    useSession.setState({ permissions: ['view_requests'] });
    render(
      <MemoryRouter>
        <Routes>
          <Route element={<RequirePermission any={['view_audit']} />}>
            <Route path="/" element={<p>audit rows</p>} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );
    expect(screen.queryByText('audit rows')).toBeNull();
    expect(screen.getByRole('alert')).toBeTruthy();
  });

  it('builds navigation from permissions', () => {
    const labels = navFor(['view_requests', 'create_request'], 'citizen').map((i) => i.label);
    expect(labels).toEqual(['Dashboard', 'My requests', 'Notifications', 'My account']);
  });
});

describe('paged table', () => {
  const page = (n: number) => json(200, { data: [{ id: `row-${n}` }], pagination: { page: n, per_page: 20, total: 21, total_pages: 2 } });

  it('requests the next page from the server', async () => {
    const fetch = mockFetch(page(1), page(2));
    render(<PagedTable<{ id: string }> path="/things" rowKey={(r) => r.id} columns={[{ head: 'Id', cell: (r) => r.id }]} />);
    await screen.findByText('row-1');
    fireEvent.click(screen.getByRole('button', { name: 'Next' }));
    await screen.findByText('row-2');
    await waitFor(() => expect(String(fetch.mock.calls[1]![0])).toContain('page=2'));
  });
});
