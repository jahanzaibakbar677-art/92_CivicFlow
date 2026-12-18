import { Link, Navigate, useLocation } from 'react-router';
import { api } from '../api/client';
import type { AuthResponse, PublicMunicipality } from '../api/types';
import { useSession } from '../auth/store';
import { ActionForm } from '../components/ActionForm';
import { Card, Load } from '../components/ui';
import { useApi } from '../lib/useApi';

const signIn = (r: AuthResponse) => useSession.getState().signIn(r.access_token, r.user);

export function Login() {
  const token = useSession((s) => s.token);
  const from = (useLocation().state as { from?: string } | null)?.from ?? '/';
  if (token) return <Navigate to={from} replace />;
  return (
    <div className="auth">
      <h1>CivicFlow</h1>
      <p className="muted">Municipal service requests and public works</p>
      <Card title="Log in">
        <ActionForm
          submit="Log in"
          keep
          success="Signed in."
          fields={[
            { name: 'email', label: 'Email', type: 'email', required: true },
            { name: 'password', label: 'Password', type: 'password', required: true },
          ]}
          onSubmit={(v) => api.post<AuthResponse>('/auth/login', v).then(signIn)}
        />
        <p>
          Resident without an account? <Link to="/register">Register</Link>
        </p>
      </Card>
    </div>
  );
}

export function Register() {
  const token = useSession((s) => s.token);
  const municipalities = useApi<PublicMunicipality[]>('/public/municipalities');
  if (token) return <Navigate to="/" replace />;
  return (
    <div className="auth">
      <h1>CivicFlow</h1>
      <Card title="Create a resident account">
        <Load of={municipalities}>
          {(list) => (
            <ActionForm
              submit="Register"
              keep
              success="Account created."
              fields={[
                { name: 'municipality_code', label: 'Municipality', type: 'select', required: true, options: list.map((m) => ({ value: m.code, label: m.name })) },
                { name: 'full_name', label: 'Full name', required: true, maxLength: 120 },
                { name: 'email', label: 'Email', type: 'email', required: true },
                { name: 'phone', label: 'Phone', maxLength: 30 },
                { name: 'password', label: 'Password', type: 'password', required: true, minLength: 10, maxLength: 128, help: 'At least 10 characters.' },
              ]}
              onSubmit={(v) => api.post<AuthResponse>('/auth/register', v).then(signIn)}
            />
          )}
        </Load>
        <p>
          <Link to="/login">Back to log in</Link>
        </p>
      </Card>
    </div>
  );
}
