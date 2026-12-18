import { api } from '../api/client';
import type { AuthResponse, User } from '../api/types';
import { useSession } from '../auth/store';
import { ActionForm } from '../components/ActionForm';
import { Card, Page } from '../components/ui';

export function Profile() {
  const { user, permissions, setProfile } = useSession();
  if (!user) return null;
  return (
    <Page title="My account">
      <div className="grid">
        <Card title="Profile">
          <p className="muted">{user.email}</p>
          <ActionForm
            submit="Save profile"
            keep
            fields={[
              { name: 'full_name', label: 'Full name', value: user.full_name, required: true },
              { name: 'phone', label: 'Phone', value: user.phone },
              { name: 'address', label: 'Address', value: user.address },
            ]}
            onSubmit={(v) => api.patch<User>('/auth/me', v).then((u) => setProfile(u, permissions))}
          />
        </Card>
        <Card title="Change password">
          <ActionForm
            submit="Change password"
            success="Password changed. Other sessions are signed out."
            fields={[
              { name: 'current_password', label: 'Current password', type: 'password', required: true },
              { name: 'new_password', label: 'New password', type: 'password', required: true, minLength: 10 },
            ]}
            // The old token is revoked; swap in the new one without leaving the page.
            onSubmit={(v) => api.post<AuthResponse>('/auth/change-password', v).then((r) => useSession.setState({ token: r.access_token, user: r.user }))}
          />
        </Card>
      </div>
    </Page>
  );
}
