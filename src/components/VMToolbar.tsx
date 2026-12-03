import {
  Expand,
  Pause,
  Play,
  Power,
  RotateCcw,
  Monitor,
  MousePointer2,
} from "lucide-react";
import type { VMConfig, VMSnapshot } from "../engine/types";
import { Brand } from "./Navbar";
export function VMToolbar({
  config,
  state,
  uptime,
  native,
  onFit,
  onPause,
  onRestart,
  onFullscreen,
  onShutdown,
  onCapture,
}: {
  config: VMConfig;
  state: VMSnapshot;
  uptime: number;
  native: boolean;
  onFit: () => void;
  onPause: () => void;
  onRestart: () => void;
  onFullscreen: () => void;
  onShutdown: () => void;
  onCapture: () => void;
}) {
  const working = !["loading", "initializing", "error", "stopped"].includes(
    state.status,
  );
  return (
    <header className="vm-toolbar">
      <Brand />
      <span className="toolbar-divider" />
      <div className="session-info">
        <strong>{config.name}</strong>
        <span>Linux Desktop</span>
      </div>
      <span
        className={`status ${working && state.status !== "paused" ? "running" : ""}`}
      >
        <i />
        {state.status === "graphics"
          ? "Running"
          : state.status === "paused"
            ? "Paused"
            : state.status === "error"
              ? "Error"
              : "Starting"}
      </span>
      <div className="vm-metadata">
        <span className="mono">{config.memory} MB</span>
        <span className="mono uptime">
          {Math.floor(uptime / 3600)
            .toString()
            .padStart(2, "0")}
          :{Math.floor(uptime / 60) % 60 < 10 ? "0" : ""}
          {Math.floor(uptime / 60) % 60}:
          {(uptime % 60).toString().padStart(2, "0")}
        </span>
      </div>
      <div className="toolbar-actions">
        <button
          title={native ? "Fit to viewport" : "Native resolution"}
          aria-label={native ? "Fit to viewport" : "Native resolution"}
          onClick={onFit}
        >
          <Monitor size={17} />
        </button>
        <button
          disabled={!working || state.status === "paused"}
          title="Capture mouse (Escape to release)"
          aria-label="Capture mouse"
          onClick={onCapture}
        >
          <MousePointer2 size={17} />
        </button>
        <button
          disabled={!working}
          title={state.status === "paused" ? "Resume" : "Pause"}
          aria-label={state.status === "paused" ? "Resume" : "Pause"}
          onClick={onPause}
        >
          {state.status === "paused" ? <Play size={17} /> : <Pause size={17} />}
        </button>
        <button
          disabled={!working && state.status !== "error"}
          title="Restart with a clean session"
          aria-label="Restart"
          onClick={onRestart}
        >
          <RotateCcw size={17} />
        </button>
        <button
          title="Fullscreen"
          aria-label="Fullscreen"
          onClick={onFullscreen}
        >
          <Expand size={17} />
        </button>
        <span className="toolbar-divider" />
        <button
          className="shutdown"
          title="Shut down and discard session"
          aria-label="Shutdown"
          onClick={onShutdown}
        >
          <Power size={17} />
        </button>
      </div>
    </header>
  );
}
