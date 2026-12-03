import { Box, Github, Sun, Moon } from "lucide-react";
export function Brand() {
  return (
    <span className="brand">
      <Box size={23} strokeWidth={1.6} />
      <span>OpenVM</span>
    </span>
  );
}
export function Navbar({
  theme,
  onTheme,
  onDocs,
}: {
  theme: string;
  onTheme: () => void;
  onDocs: () => void;
}) {
  return (
    <nav className="navbar">
      <a className="brand-link" href="#" aria-label="OpenVM home">
        <Brand />
      </a>
      <div className="nav-links">
        <button onClick={onDocs}>Documentation</button>
        <a href="https://github.com/copy/v86" target="_blank" rel="noreferrer">
          <Github size={16} />
          GitHub
        </a>
        <span className="toolbar-divider" />
        <button
          className="icon-button"
          onClick={onTheme}
          aria-label={`Switch to ${theme === "dark" ? "light" : "dark"} mode`}
        >
          {theme === "dark" ? <Sun size={18} /> : <Moon size={18} />}
        </button>
      </div>
    </nav>
  );
}
