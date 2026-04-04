import { Trash2 } from "lucide-react";

export default function Trash() {
  return (
    <div className="space-y-4 animate-fade-in">
      <div className="flex items-center justify-between">
        <h2 className="text-base font-semibold" style={{ color: "var(--text)" }}>Trash (0 profiles)</h2>
        <button className="px-3 py-2 rounded-lg text-sm cursor-pointer" style={{ background: "var(--color-error)15", color: "var(--color-error)" }}>
          Empty Trash
        </button>
      </div>
      <div className="flex flex-col items-center justify-center py-20 rounded-lg border" style={{ background: "var(--surface)", borderColor: "var(--border)" }}>
        <div className="w-20 h-20 rounded-2xl flex items-center justify-center mb-6" style={{ background: "var(--text-muted)10", color: "var(--text-muted)" }}>
          <Trash2 size={40} strokeWidth={1.5} />
        </div>
        <h3 className="text-lg font-semibold mb-2" style={{ color: "var(--text)" }}>Trash is empty</h3>
        <p className="text-sm" style={{ color: "var(--text-muted)" }}>Deleted profiles will appear here for 30 days before permanent removal.</p>
      </div>
    </div>
  );
}
