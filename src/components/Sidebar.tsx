import { NavLink, useLocation } from "react-router-dom";
import {
  LayoutDashboard,
  Users,
  Globe,
  FolderOpen,
  Trash2,
  Puzzle,
  Bot,
  UserPlus,
  Settings,
  PanelLeftClose,
  PanelLeft,
} from "lucide-react";
import { useUIStore } from "../stores/useUIStore";

const navItems = [
  { to: "/", icon: LayoutDashboard, label: "Dashboard" },
  { to: "/profiles", icon: Users, label: "Profiles" },
  { to: "/proxy", icon: Globe, label: "Proxy" },
  { to: "/groups", icon: FolderOpen, label: "Groups" },
  { to: "/trash", icon: Trash2, label: "Trash" },
  { to: "/extensions", icon: Puzzle, label: "Extensions" },
  { to: "/automation", icon: Bot, label: "Automation" },
  { to: "/team", icon: UserPlus, label: "Team" },
  { to: "/settings", icon: Settings, label: "Settings" },
];

export default function Sidebar() {
  const expanded = useUIStore((s) => s.sidebarExpanded);
  const toggleSidebar = useUIStore((s) => s.toggleSidebar);

  return (
    <aside
      className="flex flex-col h-full border-r transition-all duration-200 ease-in-out shrink-0"
      style={{
        width: expanded ? "var(--sidebar-width)" : "var(--sidebar-collapsed)",
        background: "var(--surface)",
        borderColor: "var(--border)",
      }}
    >
      {/* Logo */}
      <div
        className="flex items-center gap-3 px-4 shrink-0"
        style={{ height: "var(--header-height)" }}
      >
        <div
          className="w-8 h-8 rounded-lg flex items-center justify-center font-bold text-white text-sm shrink-0"
          style={{
            background: "linear-gradient(135deg, var(--color-primary), var(--color-secondary))",
          }}
        >
          C
        </div>
        {expanded && (
          <span className="font-bold text-base truncate" style={{ color: "var(--text)" }}>
            Cloneind
          </span>
        )}
      </div>

      {/* Navigation */}
      <nav className="flex-1 px-2 py-2 space-y-1 overflow-y-auto">
        {navItems.map((item) => (
          <NavLink
            key={item.to}
            to={item.to}
            end={item.to === "/"}
            className={({ isActive }) =>
              `flex items-center gap-3 px-3 py-2.5 rounded-lg text-sm font-medium transition-colors duration-100
              ${isActive
                ? "text-white"
                : "hover:opacity-80"
              }`
            }
            style={({ isActive }) => ({
              background: isActive ? "var(--color-primary)" : "transparent",
              color: isActive ? "white" : "var(--text-muted)",
            })}
            title={!expanded ? item.label : undefined}
          >
            <item.icon size={20} className="shrink-0" />
            {expanded && <span className="truncate">{item.label}</span>}
          </NavLink>
        ))}
      </nav>

      {/* Collapse Toggle */}
      <button
        onClick={toggleSidebar}
        className="flex items-center justify-center gap-3 px-3 py-3 border-t transition-colors duration-100 cursor-pointer"
        style={{
          borderColor: "var(--border)",
          color: "var(--text-muted)",
        }}
        onMouseEnter={(e) => (e.currentTarget.style.background = "var(--surface-2)")}
        onMouseLeave={(e) => (e.currentTarget.style.background = "transparent")}
        title={expanded ? "Collapse sidebar" : "Expand sidebar"}
      >
        {expanded ? <PanelLeftClose size={20} /> : <PanelLeft size={20} />}
        {expanded && <span className="text-sm">Collapse</span>}
      </button>
    </aside>
  );
}
