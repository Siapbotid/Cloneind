import { Outlet } from "react-router-dom";
import Sidebar from "../components/Sidebar";
import Header from "../components/Header";
import StatusBar from "../components/StatusBar";
import { useUIStore } from "../stores/useUIStore";

export default function MainLayout() {
  const sidebarExpanded = useUIStore((s) => s.sidebarExpanded);

  return (
    <div className="flex h-screen w-screen overflow-hidden" style={{ background: "var(--bg)" }}>
      {/* Sidebar */}
      <Sidebar />

      {/* Main Content Area */}
      <div className="flex flex-col flex-1 min-w-0">
        {/* Header */}
        <Header />

        {/* Page Content */}
        <main
          className="flex-1 overflow-auto p-6"
          style={{ background: "var(--bg)" }}
        >
          <Outlet />
        </main>

        {/* Status Bar */}
        <StatusBar />
      </div>
    </div>
  );
}
