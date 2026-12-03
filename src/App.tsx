import { useEffect, useState } from "react";
import { Workspace } from "./pages/Workspace";
import { Home } from "./pages/Home";
import type { VMConfig } from "./engine/types";
export default function App() {
  const [config, setConfig] = useState<VMConfig | null>(null);
  const [theme, setTheme] = useState(() => {
    try {
      return localStorage.getItem("openvm-theme") === "light"
        ? "light"
        : "dark";
    } catch {
      return "dark";
    }
  });
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    try {
      localStorage.setItem("openvm-theme", theme);
    } catch {}
  }, [theme]);
  return config ? (
    <Workspace config={config} onExit={() => setConfig(null)} />
  ) : (
    <Home
      onLaunch={setConfig}
      theme={theme}
      onTheme={() => setTheme(theme === "dark" ? "light" : "dark")}
    />
  );
}
