import { useSession } from '../auth/store';

export const API_URL: string = import.meta.env.VITE_API_URL ?? 'http://127.0.0.1:8080/api/v1';

export class ApiError extends Error {
  readonly status: number;
  readonly code: string;
  readonly details?: unknown;

  constructor(status: number, code: string, message: string, details?: unknown) {
    super(message);
    this.status = status;
    this.code = code;
    this.details = details;
  }
}

export type Query = Record<string, string | number | boolean | undefined | null>;

export function withQuery(path: string, query: Query = {}): string {
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(query)) {
    if (value !== undefined && value !== null && value !== '') params.set(key, String(value));
  }
  const text = params.toString();
  return text ? `${path}?${text}` : path;
}

/** Turns the validator's `{ field: [{ code, message }] }` details into readable lines. */
export function describeDetails(details: unknown): string[] {
  if (!details || typeof details !== 'object') return [];
  return Object.entries(details as Record<string, unknown>).map(([field, problems]) => {
    const list = Array.isArray(problems) ? (problems as { code?: string; message?: string }[]) : [];
    const text = list.map((p) => p.message ?? p.code).filter(Boolean).join(', ');
    return `${field.replace(/_/g, ' ')}: ${text || 'invalid'}`;
  });
}

async function request<T>(method: string, path: string, body?: unknown, headers: Record<string, string> = {}): Promise<T> {
  const { token, municipalityId, user } = useSession.getState();
  const all: Record<string, string> = { ...headers };
  if (token) all.Authorization = `Bearer ${token}`;
  if (user?.role === 'platform_admin' && municipalityId) all['X-Municipality-Id'] = municipalityId;
  if (body !== undefined) all['Content-Type'] = 'application/json';

  let response: Response;
  try {
    response = await fetch(API_URL + path, {
      method,
      headers: all,
      body: body === undefined ? undefined : JSON.stringify(body),
    });
  } catch {
    throw new ApiError(0, 'network_error', 'The server could not be reached. Check that the API is running.');
  }

  if (response.status === 204) return undefined as T;
  const data = await response.json().catch(() => null);
  if (!response.ok) {
    // An expired or revoked token ends the session; a failed login must not.
    if (response.status === 401 && token && useSession.getState().token === token) useSession.getState().clear();
    throw new ApiError(
      response.status,
      data?.error?.code ?? 'http_error',
      data?.error?.message ?? `Request failed (${response.status})`,
      data?.error?.details,
    );
  }
  return data as T;
}

export const api = {
  get: <T>(path: string) => request<T>('GET', path),
  post: <T>(path: string, body?: unknown, headers?: Record<string, string>) => request<T>('POST', path, body, headers),
  patch: <T>(path: string, body: unknown) => request<T>('PATCH', path, body),
  put: <T>(path: string, body: unknown) => request<T>('PUT', path, body),
  del: <T>(path: string) => request<T>('DELETE', path),
};
