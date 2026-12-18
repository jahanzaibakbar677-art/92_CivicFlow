import { useCallback, useEffect, useState } from 'react';
import { api, ApiError } from '../api/client';

export interface Loadable<T> {
  data: T | undefined;
  error: ApiError | undefined;
  loading: boolean;
  reload: () => void;
}

/** GET `path` (skipped when null). Previous data stays visible while the same path reloads. */
export function useApi<T>(path: string | null): Loadable<T> {
  const [state, setState] = useState<{ path: string | null; data?: T; error?: ApiError; done: number }>({ path, done: -1 });
  const [tick, setTick] = useState(0);

  useEffect(() => {
    if (path === null) return;
    let live = true;
    api.get<T>(path).then(
      (data) => live && setState({ path, data, done: tick }),
      (error: ApiError) => live && setState({ path, error, done: tick }),
    );
    return () => {
      live = false;
    };
  }, [path, tick]);

  const reload = useCallback(() => setTick((t) => t + 1), []);
  const current = state.path === path;
  return {
    data: current ? state.data : undefined,
    error: current ? state.error : undefined,
    loading: path !== null && (!current || state.done !== tick),
    reload,
  };
}
