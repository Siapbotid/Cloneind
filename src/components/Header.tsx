import { Search, Plus, Zap, Sun, Moon } from "lucide-react";
import { useUIStore } from "../stores/useUIStore";
import { useLocation } from "react-router-dom";

const pageTitles: Record<string, string> = {
  "/": "Dashboard",
  "/profiles": "Profiles",
  "/proxy": "Proxy",
  "/groups": "Groups",
  "/trash": "Trash",
  "/extensions": "Extensions",
  "/automation": "Automation",
  "/team": "Team",
  "/settings": "Settings",
};

export default function Header() {
  const theme = useUIStore((s) => s.theme);
  const toggleTheme = useUIStore((s) => s.toggleTheme);
  const location = useLocation();
  const pageTitle = pageTitles[location.pathname] || "Cloneind";

  return (
    <header
      className="flex items-center justify-between px-6 border-b shrink-0"
      style={{
        height: "var(--header-height)",
        background: "var(--surface)",
        borderColor: "var(--border)",
      }}
    >
      {/* Left: Page title */}
      <h1 className="text-lg font-semibold" style={{ color: "var(--text)" }}>
        {pageTitle}
      </h1>

      {/* Center: Search */}
      <div className="flex items-center flex-1 max-w-md mx-8">
        <div
          className="flex items-center gap-2 w-full px-3 py-2 rounded-lg border text-sm transition-colors"
          style={{
            background: "var(--surface-2)",
            borderColor: "var(--border)",
            color: "var(--text-muted)",
          }}
        >
          <Search size={16} />
          <span className="flex-1">Search profiles...</span>
          <kbd
            className="text-xs px-1.5 py-0.5 rounded"
            style={{
              background: "var(--border)",
              color: "var(--text-muted)",
            }}
          >
            Ctrl+K
          </kbd>
        </div>
      </div>

      {/* Right: Actions */}
      <div className="flex items-center gap-2">
        {/* Theme Toggle */}
        <button
          onClick={toggleTheme}
          className="p-2 rounded-lg transition-colors cursor-pointer"
          style={{ color: "var(--text-muted)" }}
          onMouseEnter={(e) => (e.currentTarget.style.background = "var(--surface-2)")}
          onMouseLeave={(e) => (e.currentTarget.style.background = "transparent")}
          title={theme === "dark" ? "Switch to light" : "Switch to dark"}
        >
          {theme === "dark" ? <Sun size={18} /> : <Moon size={18} />}
        </button>

        {/* Quick Create */}
        <button
          className="flex items-center gap-1.5 px-3 py-2 rounded-lg text-sm font-medium transition-colors cursor-pointer"
          style={{
            background: "var(--surface-2)",
            color: "var(--text)",
          }}
          onMouseEnter={(e) => (e.currentTarget.style.background = "var(--border)")}
          onMouseLeave={(e) => (e.currentTarget.style.background = "var(--surface-2)")}
        >
          <Zap size={16} />
          Quick
        </button>

        {/* New Profile */}
        <button
          className="flex items-center gap-1.5 px-4 py-2 rounded-lg text-sm font-medium text-white transition-colors cursor-pointer"
          style={{ background: "var(--color-primary)" }}
          onMouseEnter={(e) => (e.currentTarget.style.background = "var(--color-primary-hover)")}
          onMouseLeave={(e) => (e.currentTarget.style.background = "var(--color-primary)")}
        >
          <Plus size={16} />
          New Profile
        </button>
      </div>
    </header>
  );
}
