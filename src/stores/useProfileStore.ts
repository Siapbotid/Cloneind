import { create } from "zustand";

export interface BrowserProfile {
  id: string;
  name: string;
  group_id?: string;
  tags: string[];
  status: "idle" | "running" | "error";
  os: string;
  browser_version: string;
  proxy_name?: string;
  proxy_type?: string;
  proxy_country?: string;
  last_opened_at?: number;
  created_at: number;
}

interface ProfileStore {
  profiles: BrowserProfile[];
  selectedIds: Set<string>;
  filter: string;
  sortBy: "name" | "created_at" | "last_opened_at" | "status";
  sortOrder: "asc" | "desc";
  viewMode: "grid" | "table" | "list";
  isLoading: boolean;

  setFilter: (filter: string) => void;
  setSort: (sortBy: ProfileStore["sortBy"], order: ProfileStore["sortOrder"]) => void;
  setViewMode: (mode: ProfileStore["viewMode"]) => void;
  toggleSelect: (id: string) => void;
  selectAll: () => void;
  deselectAll: () => void;
  fetchProfiles: () => Promise<void>;
}

export const useProfileStore = create<ProfileStore>((set, get) => ({
  profiles: [],
  selectedIds: new Set(),
  filter: "",
  sortBy: "created_at",
  sortOrder: "desc",
  viewMode: "grid",
  isLoading: false,

  setFilter: (filter) => set({ filter }),
  setSort: (sortBy, sortOrder) => set({ sortBy, sortOrder }),
  setViewMode: (viewMode) => set({ viewMode }),

  toggleSelect: (id) =>
    set((s) => {
      const next = new Set(s.selectedIds);
      next.has(id) ? next.delete(id) : next.add(id);
      return { selectedIds: next };
    }),

  selectAll: () =>
    set((s) => ({
      selectedIds: new Set(s.profiles.map((p) => p.id)),
    })),

  deselectAll: () => set({ selectedIds: new Set() }),

  fetchProfiles: async () => {
    set({ isLoading: true });
    // TODO: Tauri IPC invoke('list_profiles', ...)
    set({ isLoading: false });
  },
}));
