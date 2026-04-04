import { create } from "zustand";

interface ProxyStore {
  proxies: Array<{
    id: string;
    name: string;
    type: "http" | "https" | "socks4" | "socks5";
    host: string;
    port: number;
    status: "unchecked" | "alive" | "dead" | "slow";
    latency_ms?: number;
    country?: string;
  }>;
  isLoading: boolean;
  fetchProxies: () => Promise<void>;
}

export const useProxyStore = create<ProxyStore>((set) => ({
  proxies: [],
  isLoading: false,
  fetchProxies: async () => {
    set({ isLoading: true });
    // TODO: Tauri IPC invoke('list_proxies', ...)
    set({ isLoading: false });
  },
}));
