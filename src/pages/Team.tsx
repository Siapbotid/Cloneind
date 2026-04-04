import { UserPlus, Plus } from "lucide-react";

export default function Team() {
  return (
    <div className="space-y-4 animate-fade-in">
      <div className="flex items-center justify-between">
        <h2 className="text-base font-semibold" style={{ color: "var(--text)" }}>Team</h2>
      </div>
      <div className="flex flex-col items-center justify-center py-20 rounded-lg border" style={{ background: "var(--surface)", borderColor: "var(--border)" }}>
        <div className="w-20 h-20 rounded-2xl flex items-center justify-center mb-6" style={{ background: "var(--color-primary)10", color: "var(--color-primary)" }}>
          <UserPlus size={40} strokeWidth={1.5} />
        </div>
        <h3 className="text-lg font-semibold mb-2" style={{ color: "var(--text)" }}>No team yet</h3>
        <p className="text-sm mb-6" style={{ color: "var(--text-muted)" }}>Create a team to collaborate with your colleagues on shared profiles.</p>
        <button className="flex items-center gap-2 px-5 py-2.5 rounded-lg text-sm font-medium text-white cursor-pointer" style={{ background: "var(--color-primary)" }}>
          <Plus size={14} /> Create Team
        </button>
      </div>
    </div>
  );
}
