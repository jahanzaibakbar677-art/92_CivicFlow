import { useEffect, useState } from 'react';
import { Navigate, Outlet, useLocation } from 'react-router';
import { api, ApiError } from '../api/client';
import type { MeResponse, Permission } from '../api/types';
import { ErrorBox } from '../components/ui';
import { useCan, useSession } from './store';

/** Requires a session and loads the current role and permissions before rendering. */
export function RequireAuth() {
  const token = useSession((s) => s.token);
  const location = useLocation();
  const [loaded, setLoaded] = useState<string | null>(null);
  const [error, setError] = useState<ApiError>();

  useEffect(() => {
    if (!token) return;
    let live = true;
    api.get<MeResponse>('/auth/me').then(
      (me) => {
        if (!live) return;
        useSession.getState().setProfile(me.user, me.permissions);
        setError(undefined);
        setLoaded(token);
      },
      (cause: ApiError) => live && setError(cause),
    );
    return () => {
      live = false;
    };
  }, [token]);

  if (!token) return <Navigate to="/login" replace state={{ from: location.pathname }} />;
  if (error && error.status !== 401) return <ErrorBox error={error} onRetry={() => window.location.reload()} />;
  // Only the first load blocks. A token swapped by a password change must not remount the screen.
  if (loaded === null) return <p className="muted pad">Loading…</p>;
  return <Outlet />;
}

export function RequirePermission({ any }: { any: Permission[] }) {
  const can = useCan();
  if (!any.some(can)) {
    return (
      <div className="alert error" role="alert">
        Your role does not have access to this page.
      </div>
    );
  }
  return <Outlet />;
}
