import { useUIStore } from "../stores/useUIStore";

const tabs = ["General", "Browser", "Appearance", "Account", "About"];

export default function Settings() {
  const theme = useUIStore((s) => s.theme);
  const toggleTheme = useUIStore((s) => s.toggleTheme);
  const sidebarExpanded = useUIStore((s) => s.sidebarExpanded);

  return (
    <div className="space-y-6 animate-fade-in max-w-3xl">
      {/* Tabs */}
      <div className="flex gap-1 p-1 rounded-lg" style={{ background: "var(--surface)" }}>
        {tabs.map((tab, i) => (
          <button
            key={tab}
            className="px-4 py-2 rounded-md text-sm font-medium transition-colors cursor-pointer"
            style={{
              background: i === 0 ? "var(--color-primary)" : "transparent",
              color: i === 0 ? "white" : "var(--text-muted)",
            }}
          >
            {tab}
          </button>
        ))}
      </div>

      {/* General Settings (default tab) */}
      <div className="space-y-4">
        <div className="p-5 rounded-lg border space-y-4" style={{ background: "var(--surface)", borderColor: "var(--border)" }}>
          <h3 className="text-sm font-semibold" style={{ color: "var(--text)" }}>General</h3>

          <div className="flex items-center justify-between py-2">
            <div>
              <p className="text-sm" style={{ color: "var(--text)" }}>Language</p>
              <p className="text-xs" style={{ color: "var(--text-muted)" }}>Select application language</p>
            </div>
            <select className="px-3 py-1.5 rounded-md text-sm border" style={{ background: "var(--surface-2)", borderColor: "var(--border)", color: "var(--text)" }}>
              <option>English</option>
              <option>Bahasa Indonesia</option>
            </select>
          </div>

          <div className="flex items-center justify-between py-2">
            <div>
              <p className="text-sm" style={{ color: "var(--text)" }}>Start on system boot</p>
              <p className="text-xs" style={{ color: "var(--text-muted)" }}>Automatically launch on startup</p>
            </div>
            <div className="w-10 h-5 rounded-full relative cursor-pointer" style={{ background: "var(--border)" }}>
              <div className="w-4 h-4 rounded-full absolute top-0.5 left-0.5 transition-transform" style={{ background: "var(--text-muted)" }}></div>
            </div>
          </div>

          <div className="flex items-center justify-between py-2">
            <div>
              <p className="text-sm" style={{ color: "var(--text)" }}>Minimize to tray</p>
              <p className="text-xs" style={{ color: "var(--text-muted)" }}>Minimize instead of close</p>
            </div>
            <div className="w-10 h-5 rounded-full relative cursor-pointer" style={{ background: "var(--color-primary)" }}>
              <div className="w-4 h-4 rounded-full absolute top-0.5 right-0.5 transition-transform" style={{ background: "white" }}></div>
            </div>
          </div>
        </div>

        <div className="p-5 rounded-lg border space-y-4" style={{ background: "var(--surface)", borderColor: "var(--border)" }}>
          <h3 className="text-sm font-semibold" style={{ color: "var(--text)" }}>Appearance</h3>

          <div className="flex items-center justify-between py-2">
            <div>
              <p className="text-sm" style={{ color: "var(--text)" }}>Theme</p>
              <p className="text-xs" style={{ color: "var(--text-muted)" }}>Current: {theme}</p>
            </div>
            <div className="flex gap-2">
              {(["dark", "light"] as const).map((t) => (
                <button
                  key={t}
                  onClick={t !== theme ? toggleTheme : undefined}
                  className="px-3 py-1.5 rounded-md text-sm capitalize cursor-pointer"
                  style={{
                    background: t === theme ? "var(--color-primary)" : "var(--surface-2)",
                    color: t === theme ? "white" : "var(--text-muted)",
                  }}
                >
                  {t}
                </button>
              ))}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
