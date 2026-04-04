import { create } from "zustand";

interface UIStore {
  sidebarExpanded: boolean;
  theme: "dark" | "light";
  activeModal: string | null;
  toasts: Array<{
    id: string;
    type: "success" | "error" | "warning" | "info";
    title: string;
    message: string;
  }>;

  toggleSidebar: () => void;
  toggleTheme: () => void;
  openModal: (name: string) => void;
  closeModal: () => void;
  addToast: (toast: Omit<UIStore["toasts"][0], "id">) => void;
  removeToast: (id: string) => void;
}

export const useUIStore = create<UIStore>((set) => ({
  sidebarExpanded: true,
  theme: "dark",
  activeModal: null,
  toasts: [],

  toggleSidebar: () => set((s) => ({ sidebarExpanded: !s.sidebarExpanded })),

  toggleTheme: () =>
    set((s) => {
      const newTheme = s.theme === "dark" ? "light" : "dark";
      document.documentElement.setAttribute("data-theme", newTheme);
      return { theme: newTheme };
    }),

  openModal: (name) => set({ activeModal: name }),
  closeModal: () => set({ activeModal: null }),

  addToast: (toast) =>
    set((s) => ({
      toasts: [...s.toasts.slice(-2), { ...toast, id: crypto.randomUUID() }],
    })),

  removeToast: (id) =>
    set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })),
}));
