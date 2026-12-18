import { create } from 'zustand';
import { createJSONStorage, persist } from 'zustand/middleware';
import type { Permission, User } from '../api/types';

interface Session {
  token: string | null;
  user: User | null;
  permissions: Permission[];
  /** Tenant selected by a platform administrator. */
  municipalityId: string | null;
  signIn: (token: string, user: User) => void;
  setProfile: (user: User, permissions: Permission[]) => void;
  setMunicipality: (id: string) => void;
  clear: () => void;
}

const empty = { token: null, user: null, permissions: [] as Permission[], municipalityId: null };

// sessionStorage: survives a reload, ends with the tab. There is no refresh token.
export const useSession = create<Session>()(
  persist(
    (set) => ({
      ...empty,
      signIn: (token, user) => set({ ...empty, token, user }),
      setProfile: (user, permissions) => set({ user, permissions }),
      setMunicipality: (municipalityId) => set({ municipalityId }),
      clear: () => set(empty),
    }),
    { name: 'civicflow.session', storage: createJSONStorage(() => sessionStorage) },
  ),
);

export function useCan() {
  const permissions = useSession((s) => s.permissions);
  return (permission: Permission) => permissions.includes(permission);
}
