import { FolderOpen, Plus } from "lucide-react";

export default function Groups() {
  return (
    <div className="space-y-4 animate-fade-in">
      <div className="flex items-center justify-between">
        <h2 className="text-base font-semibold" style={{ color: "var(--text)" }}>Manage Groups</h2>
        <button className="flex items-center gap-1.5 px-4 py-2 rounded-lg text-sm font-medium text-white cursor-pointer" style={{ background: "var(--color-primary)" }}>
          <Plus size={14} /> New Group
        </button>
      </div>
      <div className="flex flex-col items-center justify-center py-20 rounded-lg border" style={{ background: "var(--surface)", borderColor: "var(--border)" }}>
        <div className="w-20 h-20 rounded-2xl flex items-center justify-center mb-6" style={{ background: "var(--color-secondary)10", color: "var(--color-secondary)" }}>
          <FolderOpen size={40} strokeWidth={1.5} />
        </div>
        <h3 className="text-lg font-semibold mb-2" style={{ color: "var(--text)" }}>No groups created</h3>
        <p className="text-sm mb-6" style={{ color: "var(--text-muted)" }}>Organize your profiles into groups for easier management.</p>
        <button className="px-5 py-2.5 rounded-lg text-sm font-medium text-white cursor-pointer" style={{ background: "var(--color-primary)" }}>+ Create Group</button>
      </div>
    </div>
  );
}
