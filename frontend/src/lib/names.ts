import type { Category, Department, Paged, StaffMember } from '../api/types';
import { useCan } from '../auth/store';
import { useApi } from './useApi';

/** Lookups that turn ids into names. */
export function useDepartments() {
  const { data } = useApi<Department[]>('/departments');
  const list = data ?? [];
  return {
    list,
    name: (id?: string | null) => list.find((d) => d.id === id)?.name ?? '—',
    options: list.filter((d) => d.active).map((d) => ({ value: d.id, label: d.name })),
  };
}

export function useCategories() {
  const { data } = useApi<Category[]>('/categories');
  const list = data ?? [];
  return {
    list,
    name: (id?: string | null) => list.find((c) => c.id === id)?.name ?? '—',
    options: list.filter((c) => c.active).map((c) => ({ value: c.id, label: c.name })),
  };
}

/** Staff directory; empty for roles without `view_staff`. */
export function useStaff() {
  const can = useCan();
  const { data } = useApi<Paged<StaffMember>>(can('view_staff') ? '/staff?per_page=100' : null);
  const list = data?.data ?? [];
  return {
    list,
    name: (id?: string | null) => (id ? (list.find((s) => s.id === id)?.full_name ?? 'Staff member') : '—'),
    options: (role?: StaffMember['role'], departmentId?: string) =>
      list
        .filter((s) => (!role || s.role === role) && (!departmentId || s.department_id === departmentId) && s.status === 'active')
        .map((s) => ({ value: s.id, label: s.full_name })),
  };
}
