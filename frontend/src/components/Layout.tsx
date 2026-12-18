import { useEffect, useState } from 'react';
import { NavLink, Outlet, useLocation } from 'react-router';
import { withQuery } from '../api/client';
import type { Municipality, Paged, Notification } from '../api/types';
import { useSession } from '../auth/store';
import { navFor } from '../lib/nav';
import { label } from '../lib/format';
import { useApi } from '../lib/useApi';

export function Layout() {
  const { user, permissions, municipalityId, setMunicipality, clear } = useSession();
  const location = useLocation();
  const [open, setOpen] = useState(false);
  const platform = user?.role === 'platform_admin';
  const municipalities = useApi<Municipality[]>(platform ? '/municipalities' : null);
  const ready = !platform || Boolean(municipalityId);

  useEffect(() => {
    const first = municipalities.data?.[0];
    if (platform && !municipalityId && first) setMunicipality(first.id);
  }, [platform, municipalityId, municipalities.data, setMunicipality]);

  // No push channel: the unread badge is polled.
  const unread = useApi<Paged<Notification>>(ready ? withQuery('/notifications', { unread: true, per_page: 1 }) : null);
  const { reload } = unread;
  useEffect(() => {
    reload();
    const timer = setInterval(reload, 30_000);
    return () => clearInterval(timer);
  }, [reload, location.pathname]);

  return (
    <div className="shell">
      <header className="topbar">
        <button type="button" className="menu secondary" aria-expanded={open} onClick={() => setOpen(!open)}>
          Menu
        </button>
        <strong className="brand">CivicFlow</strong>
        <span className="spacer" />
        {platform && (
          <select aria-label="Municipality" value={municipalityId ?? ''} onChange={(e) => setMunicipality(e.target.value)}>
            {(municipalities.data ?? []).map((m) => (
              <option key={m.id} value={m.id}>
                {m.name}
              </option>
            ))}
          </select>
        )}
        <span className="who">
          {user?.full_name}
          <small>{user && label(user.role)}</small>
        </span>
        <button type="button" className="secondary" onClick={clear}>
          Log out
        </button>
      </header>
      <nav className={open ? 'side open' : 'side'} onClick={() => setOpen(false)}>
        {navFor(permissions, user?.role).map((item) => (
          <NavLink key={item.to} to={item.to} end={item.to === '/'}>
            {item.label}
            {item.to === '/notifications' && unread.data && unread.data.pagination.total > 0 && (
              <span className="count">{unread.data.pagination.total}</span>
            )}
          </NavLink>
        ))}
      </nav>
      {/* Remount on tenant change so no screen keeps another municipality's data. */}
      <main key={municipalityId ?? 'own'}>{ready || location.pathname === '/admin' ? <Outlet /> : <p className="muted">Select or create a municipality.</p>}</main>
    </div>
  );
}
