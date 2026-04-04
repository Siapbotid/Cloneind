import { create } from "zustand";

interface SettingsStore {
  settings: {
    language: string;
    autoLaunch: boolean;
    minimizeToTray: boolean;
    telemetry: boolean;
    chromiumPath: string;
    profileStoragePath: string;
  };
  isLoading: boolean;
  fetchSettings: () => Promise<void>;
  updateSettings: (partial: Partial<SettingsStore["settings"]>) => void;
}

export const useSettingsStore = create<SettingsStore>((set) => ({
  settings: {
    language: "en",
    autoLaunch: false,
    minimizeToTray: true,
    telemetry: false,
    chromiumPath: "",
    profileStoragePath: "",
  },
  isLoading: false,

  fetchSettings: async () => {
    set({ isLoading: true });
    // TODO: Tauri IPC invoke('get_settings')
    set({ isLoading: false });
  },

  updateSettings: (partial) =>
    set((s) => ({ settings: { ...s.settings, ...partial } })),
}));
