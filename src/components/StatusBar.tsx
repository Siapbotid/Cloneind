import { Cpu, MemoryStick, Monitor } from "lucide-react";

export default function StatusBar() {
  return (
    <footer
      className="flex items-center justify-between px-4 border-t text-xs shrink-0"
      style={{
        height: "var(--statusbar-height)",
        background: "var(--surface)",
        borderColor: "var(--border)",
        color: "var(--text-muted)",
      }}
    >
      <div className="flex items-center gap-4">
        <span className="flex items-center gap-1">
          <Cpu size={12} />
          CPU: 0%
        </span>
        <span className="flex items-center gap-1">
          <MemoryStick size={12} />
          RAM: 0 MB
        </span>
      </div>

      <div className="flex items-center gap-4">
        <span className="flex items-center gap-1">
          <Monitor size={12} />
          Profiles: 0 running
        </span>
        <span>v0.1.0</span>
      </div>
    </footer>
  );
}
