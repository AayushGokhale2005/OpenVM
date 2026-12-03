import {
  Play,
  Cpu,
  HardDrive,
  GlobeLock,
  Github,
  Box,
  X,
  ExternalLink,
} from "lucide-react";
import { Navbar } from "../components/Navbar";
import { VMConfig } from "../components/VMConfig";
import type { VMConfig as Config } from "../engine/types";
import { useState } from "react";
export function Home({
  onLaunch,
  theme,
  onTheme,
}: {
  onLaunch: (config: Config) => void;
  theme: string;
  onTheme: () => void;
}) {
  const [docs, setDocs] = useState(false);
  return (
    <div className="home-shell">
      <Navbar theme={theme} onTheme={onTheme} onDocs={() => setDocs(true)} />
      <main className="home-main">
        <section className="hero">
          <h1>
            An operating system.
            <br />
            <span>Inside your browser.</span>
          </h1>
          <p>
            Launch a real Linux desktop in seconds.
            <br className="desktop-break" /> No installs, no accounts. Your
            device does the computing.
          </p>
          <a href="#configuration" className="button primary hero-launch">
            <Play size={14} fill="currentColor" />
            Launch Linux
          </a>
          <span className="hero-note">
            Powered by WebAssembly. Runs entirely on your device.
          </span>
        </section>
        <VMConfig onLaunch={onLaunch} />
        <section className="specifications" aria-label="How OpenVM runs">
          <div>
            <Cpu size={17} />
            <strong>Your device. Your compute.</strong>
            <p>A real x86 machine, emulated locally with WebAssembly.</p>
          </div>
          <div>
            <HardDrive size={17} />
            <strong>Leave no trace.</strong>
            <p>A temporary filesystem. End your session and start fresh.</p>
          </div>
          <div>
            <GlobeLock size={17} />
            <strong>A window to the web.</strong>
            <p>
              Internet access through a network relay. All computing stays on
              your device.
            </p>
          </div>
        </section>
        <div className="built-note">
          <Box size={14} />
          <span>Real Linux. Open source. Yours to explore.</span>
          <a
            href="https://github.com/copy/v86"
            target="_blank"
            rel="noreferrer"
          >
            Meet the engine <ExternalLink size={12} />
          </a>
        </div>
      </main>
      <footer className="home-footer">
        <span>
          OpenVM{" "}
          <span className="footer-muted">/ A little room to experiment.</span>
        </span>
        <div>
          <span>Built on v86</span>
          <a
            href="https://github.com/copy/v86"
            target="_blank"
            rel="noreferrer"
            aria-label="v86 on GitHub"
          >
            <Github size={16} />
          </a>
        </div>
      </footer>
      {docs && (
        <section className="docs-page" aria-label="Documentation">
          <header>
            <h2>Getting started</h2>
            <button
              className="icon-button"
              aria-label="Close documentation"
              onClick={() => setDocs(false)}
            >
              <X size={20} />
            </button>
          </header>
          <p>
            Choose your memory allocation, name your session, and launch.
            Booting this legacy Linux image can take 30–90 seconds depending on
            your device.
          </p>
          <h3>Control the desktop</h3>
          <p>
            Click inside the desktop to type. Open ATerminal, Emelfm (files), or
            Beaver (text editor) from the guest icons. Use the toolbar to pause,
            restart, change scale, or enter fullscreen.
          </p>
          <h3>Capture and release input</h3>
          <p>
            Use Capture mouse for uninterrupted relative mouse movement. Press{" "}
            <kbd>Escape</kbd> to release capture, or <kbd>Ctrl + Alt + Esc</kbd>{" "}
            to release all input. Browser and operating system shortcuts may
            remain reserved.
          </p>
          <h3>Start fresh</h3>
          <p>
            Restart and shutdown discard all guest changes. Only original boot
            assets may remain in your browser’s HTTP cache. There are no
            accounts or saved guest disks.
          </p>
          <h3>What’s running?</h3>
          <p>
            Damn Small Linux 4.11 RC2 on v86 WebAssembly. This is a real legacy
            guest with its own X11 desktop, applications, and Linux kernel.
            Networking uses the configured public or private relay. Computation
            and guest storage remain local. Legacy guest browsers cannot load
            every modern HTTPS website.
          </p>
          <a
            href="https://github.com/copy/v86"
            target="_blank"
            rel="noreferrer"
            className="button secondary"
          >
            v86 documentation <ExternalLink size={14} />
          </a>
        </section>
      )}
    </div>
  );
}
