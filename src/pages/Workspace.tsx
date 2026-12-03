import { useEffect, useRef, useState } from "react";
import { useVM } from "../hooks/useVM";
import { VMDisplay } from "../components/VMDisplay";
import { VMToolbar } from "../components/VMToolbar";
import { BootScreen } from "../components/BootScreen";
import type { VMConfig } from "../engine/types";
import { ShieldCheck, Keyboard } from "lucide-react";
export function Workspace({
  config,
  onExit,
}: {
  config: VMConfig;
  onExit: () => void;
}) {
  const { engine, screen, state } = useVM(config);
  const root = useRef<HTMLElement>(null);
  const [native, setNative] = useState(false);
  const [uptime, setUptime] = useState(0);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    if (!["booting", "graphics"].includes(state.status)) return;
    const id = setInterval(() => setUptime((s) => s + 1), 1000);
    return () => clearInterval(id);
  }, [state.status]);
  useEffect(() => {
    const handler = (e: BeforeUnloadEvent) => {
      e.preventDefault();
    };
    window.addEventListener("beforeunload", handler);
    return () => window.removeEventListener("beforeunload", handler);
  }, []);
  async function perform(action: () => Promise<void>) {
    if (busy) return;
    setBusy(true);
    setError("");
    try {
      await action();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  }
  const restart = () =>
    void perform(async () => {
      setUptime(0);
      await engine.restart();
    });
  return (
    <main className="workspace" ref={root}>
      <VMToolbar
        config={config}
        state={state}
        uptime={uptime}
        native={native}
        onFit={() => setNative(!native)}
        onPause={() =>
          void perform(() =>
            state.status === "paused" ? engine.resume() : engine.pause(),
          )
        }
        onRestart={restart}
        onFullscreen={() =>
          void perform(async () => {
            if (document.fullscreenElement) await document.exitFullscreen();
            else if (root.current?.requestFullscreen)
              await root.current.requestFullscreen();
            else throw Error("Fullscreen is unavailable in this browser.");
          })
        }
        onCapture={() => void perform(() => engine.captureMouse())}
        onShutdown={() =>
          void perform(async () => {
            await engine.destroy();
            if (document.fullscreenElement) await document.exitFullscreen();
            onExit();
          })
        }
      />
      <section className="vm-stage">
        <VMDisplay
          engine={engine}
          screen={screen}
          state={state}
          native={native}
        />
        <BootScreen state={state} onRetry={restart} />
        {state.status === "paused" && (
          <div className="paused-note">
            Execution paused{" "}
            <button onClick={() => void engine.resume()}>Resume</button>
          </div>
        )}
      </section>
      <footer className="vm-footer">
        <span>
          <ShieldCheck size={14} /> Local compute · temporary · Internet via
          relay
        </span>
        <span className="guest-mode">
          {state.width} × {state.height} ·{" "}
          {state.status === "graphics"
            ? "Graphical video active"
            : "Live guest output"}
        </span>
        <span>
          <Keyboard size={14} /> Click desktop to type · <kbd>Ctrl</kbd>
          <kbd>Alt</kbd>
          <kbd>Esc</kbd> releases input
        </span>
      </footer>
      {error && (
        <div className="workspace-error" role="alert">
          {error}
          <button onClick={() => setError("")}>Dismiss</button>
        </div>
      )}
    </main>
  );
}
