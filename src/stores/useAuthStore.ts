import { create } from "zustand";

interface AuthStore {
  user: null | {
    id: string;
    email: string;
    name: string;
    plan: "free" | "starter" | "pro" | "enterprise";
  };
  isAuthenticated: boolean;
  isLoading: boolean;
  login: (email: string, password: string) => Promise<void>;
  logout: () => void;
}

export const useAuthStore = create<AuthStore>((set) => ({
  user: null,
  isAuthenticated: false,
  isLoading: false,

  login: async (_email, _password) => {
    set({ isLoading: true });
    // TODO: Tauri IPC invoke('login', ...)
    set({ isLoading: false });
  },

  logout: () => {
    set({ user: null, isAuthenticated: false });
  },
}));
