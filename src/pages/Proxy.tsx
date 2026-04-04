import { Globe, Plus, Upload } from "lucide-react";

export default function Proxy() {
  return (
    <div className="space-y-4 animate-fade-in">
      <div className="flex items-center justify-between">
        <h2 className="text-base font-semibold" style={{ color: "var(--text)" }}>All Proxies (0)</h2>
        <div className="flex gap-2">
          <button className="flex items-center gap-1.5 px-3 py-2 rounded-lg text-sm cursor-pointer" style={{ background: "var(--surface-2)", color: "var(--text)" }}>
            <Upload size={14} /> Import
          </button>
          <button className="flex items-center gap-1.5 px-4 py-2 rounded-lg text-sm font-medium text-white cursor-pointer" style={{ background: "var(--color-primary)" }}>
            <Plus size={14} /> Add Proxy
          </button>
        </div>
      </div>
      <div className="flex flex-col items-center justify-center py-20 rounded-lg border" style={{ background: "var(--surface)", borderColor: "var(--border)" }}>
        <div className="w-20 h-20 rounded-2xl flex items-center justify-center mb-6" style={{ background: "var(--color-info)10", color: "var(--color-info)" }}>
          <Globe size={40} strokeWidth={1.5} />
        </div>
        <h3 className="text-lg font-semibold mb-2" style={{ color: "var(--text)" }}>No proxies added</h3>
        <p className="text-sm mb-6" style={{ color: "var(--text-muted)" }}>Add proxies to route your browser traffic through different IPs.</p>
        <div className="flex gap-3">
          <button className="px-5 py-2.5 rounded-lg text-sm font-medium text-white cursor-pointer" style={{ background: "var(--color-primary)" }}>+ Add Proxy</button>
          <button className="px-5 py-2.5 rounded-lg text-sm font-medium cursor-pointer" style={{ background: "var(--surface-2)", color: "var(--text)" }}>Import from File</button>
        </div>
      </div>
    </div>
  );
}
