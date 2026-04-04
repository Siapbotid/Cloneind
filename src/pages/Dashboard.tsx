import { LayoutDashboard, Users, Globe, AlertTriangle, TrendingUp } from "lucide-react";

const stats = [
  { label: "Total Profiles", value: "0", icon: Users, color: "var(--color-primary)" },
  { label: "Running", value: "0", icon: TrendingUp, color: "var(--color-running)" },
  { label: "Errors", value: "0", icon: AlertTriangle, color: "var(--color-error)" },
  { label: "Proxies Alive", value: "0", icon: Globe, color: "var(--color-info)" },
];

export default function Dashboard() {
  return (
    <div className="space-y-6 animate-fade-in">
      {/* Stats Cards */}
      <div className="grid grid-cols-4 gap-4">
        {stats.map((stat) => (
          <div
            key={stat.label}
            className="flex items-center gap-4 p-4 rounded-lg border"
            style={{
              background: "var(--surface)",
              borderColor: "var(--border)",
              boxShadow: "var(--shadow-card)",
            }}
          >
            <div
              className="w-10 h-10 rounded-lg flex items-center justify-center"
              style={{ background: `${stat.color}15`, color: stat.color }}
            >
              <stat.icon size={20} />
            </div>
            <div>
              <p className="text-2xl font-bold" style={{ color: "var(--text)" }}>
                {stat.value}
              </p>
              <p className="text-xs" style={{ color: "var(--text-muted)" }}>
                {stat.label}
              </p>
            </div>
          </div>
        ))}
      </div>

      {/* Recent Activity + Quick Actions */}
      <div className="grid grid-cols-3 gap-4">
        <div
          className="col-span-2 p-5 rounded-lg border"
          style={{
            background: "var(--surface)",
            borderColor: "var(--border)",
          }}
        >
          <h2 className="text-base font-semibold mb-4" style={{ color: "var(--text)" }}>
            Recent Activity
          </h2>
          <div className="flex flex-col items-center justify-center py-8" style={{ color: "var(--text-muted)" }}>
            <LayoutDashboard size={40} className="mb-3 opacity-30" />
            <p className="text-sm">No activity yet</p>
            <p className="text-xs mt-1">Create your first profile to get started</p>
          </div>
        </div>

        <div
          className="p-5 rounded-lg border"
          style={{
            background: "var(--surface)",
            borderColor: "var(--border)",
          }}
        >
          <h2 className="text-base font-semibold mb-4" style={{ color: "var(--text)" }}>
            Quick Actions
          </h2>
          <div className="space-y-2">
            {["+ New Profile", "Launch All", "Close All", "Check Proxies"].map((action) => (
              <button
                key={action}
                className="w-full text-left px-3 py-2 rounded-lg text-sm transition-colors cursor-pointer"
                style={{ color: "var(--text)" }}
                onMouseEnter={(e) => (e.currentTarget.style.background = "var(--surface-2)")}
                onMouseLeave={(e) => (e.currentTarget.style.background = "transparent")}
              >
                {action}
              </button>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
