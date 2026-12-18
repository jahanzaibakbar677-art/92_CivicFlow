import type { Permission, Role } from '../api/types';

interface Item {
  to: string;
  label: string;
  /** Any one of these shows the link. Presentation only: the API enforces access. */
  any?: Permission[];
}

const ITEMS: Item[] = [
  { to: '/', label: 'Dashboard' },
  { to: '/requests', label: 'Requests', any: ['view_requests'] },
  { to: '/work-orders', label: 'Work orders', any: ['view_work_orders'] },
  { to: '/inspections', label: 'Inspections', any: ['view_inspections'] },
  { to: '/workforce', label: 'Workforce', any: ['view_staff'] },
  { to: '/resources', label: 'Equipment & materials', any: ['view_resources'] },
  { to: '/finance', label: 'Budgets & costs', any: ['view_finance'] },
  { to: '/analytics', label: 'Analytics', any: ['view_analytics'] },
  { to: '/notifications', label: 'Notifications' },
  { to: '/admin', label: 'Administration', any: ['manage_municipalities', 'manage_admin_settings', 'manage_departments', 'manage_users'] },
  { to: '/audit', label: 'Audit', any: ['view_audit'] },
  { to: '/profile', label: 'My account' },
];

export function navFor(permissions: Permission[], role?: Role) {
  return ITEMS.filter((item) => !item.any || item.any.some((p) => permissions.includes(p))).map((item) =>
    item.to === '/requests' && role === 'citizen' ? { ...item, label: 'My requests' } : item,
  );
}
