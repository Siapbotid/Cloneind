import { Users, Plus, LayoutGrid, Table, List } from "lucide-react";
import { useProfileStore } from "../stores/useProfileStore";

export default function Profiles() {
  const viewMode = useProfileStore((s) => s.viewMode);
  const setViewMode = useProfileStore((s) => s.setViewMode);
  const profiles = useProfileStore((s) => s.profiles);

  return (
    <div className="space-y-4 animate-fade-in">
      {/* Toolbar */}
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <h2 className="text-base font-semibold" style={{ color: "var(--text)" }}>
            All Profiles ({profiles.length})
          </h2>
        </div>

        <div className="flex items-center gap-2">
          {/* View Mode Toggle */}
          {(["grid", "table", "list"] as const).map((mode) => {
            const Icon = mode === "grid" ? LayoutGrid : mode === "table" ? Table : List;
            return (
              <button
                key={mode}
                onClick={() => setViewMode(mode)}
                className="p-2 rounded-lg transition-colors cursor-pointer"
                style={{
                  background: viewMode === mode ? "var(--color-primary)" : "transparent",
                  color: viewMode === mode ? "white" : "var(--text-muted)",
                }}
              >
                <Icon size={16} />
              </button>
            );
          })}
        </div>
      </div>

      {/* Empty State */}
      {profiles.length === 0 && (
        <div
          className="flex flex-col items-center justify-center py-20 rounded-lg border"
          style={{
            background: "var(--surface)",
            borderColor: "var(--border)",
          }}
        >
          <div
            className="w-20 h-20 rounded-2xl flex items-center justify-center mb-6"
            style={{ background: "var(--color-primary)10", color: "var(--color-primary)" }}
          >
            <Users size={40} strokeWidth={1.5} />
          </div>
          <h3 className="text-lg font-semibold mb-2" style={{ color: "var(--text)" }}>
            No profiles yet
          </h3>
          <p className="text-sm mb-6" style={{ color: "var(--text-muted)" }}>
            Create your first browser profile to get started.
          </p>
          <button
            className="flex items-center gap-2 px-5 py-2.5 rounded-lg text-sm font-medium text-white cursor-pointer transition-colors"
            style={{ background: "var(--color-primary)" }}
            onMouseEnter={(e) => (e.currentTarget.style.background = "var(--color-primary-hover)")}
            onMouseLeave={(e) => (e.currentTarget.style.background = "var(--color-primary)")}
          >
            <Plus size={16} />
            Create First Profile
          </button>
        </div>
      )}
    </div>
  );
}
