import { Routes, Route } from "react-router-dom";
import MainLayout from "./layouts/MainLayout";
import Login from "./pages/Login";
import Register from "./pages/Register";
import Dashboard from "./pages/Dashboard";
import Profiles from "./pages/Profiles";
import Proxy from "./pages/Proxy";
import Groups from "./pages/Groups";
import Trash from "./pages/Trash";
import Extensions from "./pages/Extensions";
import Automation from "./pages/Automation";
import Team from "./pages/Team";
import Settings from "./pages/Settings";

function App() {
  return (
    <Routes>
      {/* Auth (no sidebar) */}
      <Route path="/login" element={<Login />} />
      <Route path="/register" element={<Register />} />

      {/* Main App (with sidebar) */}
      <Route path="/" element={<MainLayout />}>
        <Route index element={<Dashboard />} />
        <Route path="profiles" element={<Profiles />} />
        <Route path="proxy" element={<Proxy />} />
        <Route path="groups" element={<Groups />} />
        <Route path="trash" element={<Trash />} />
        <Route path="extensions" element={<Extensions />} />
        <Route path="automation" element={<Automation />} />
        <Route path="team" element={<Team />} />
        <Route path="settings" element={<Settings />} />
        <Route path="settings/:tab" element={<Settings />} />
      </Route>
    </Routes>
  );
}

export default App;
