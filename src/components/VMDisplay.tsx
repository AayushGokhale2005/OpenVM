import { useEffect, useRef, useState, type RefObject } from "react";
import type { VMEngine } from "../engine/VMEngine";
import type { VMSnapshot } from "../engine/types";
export function VMDisplay({
  engine,
  screen,
  state,
  native,
}: {
  engine: VMEngine;
  screen: RefObject<HTMLDivElement | null>;
  state: VMSnapshot;
  native: boolean;
}) {
  const stage = useRef<HTMLDivElement>(null);
  const [focused, setFocused] = useState(false);
  useEffect(() => {
    const fit = () => {
      if (!screen.current || !stage.current) return;
      engine.setScale(1);
      const canvas = screen.current.querySelector("canvas")!;
      const target =
        canvas.style.display === "none"
          ? screen.current.firstElementChild!
          : canvas;
      const rect = target.getBoundingClientRect();
      if (rect.width && rect.height) {
        const ratio = native
          ? 1
          : Math.min(
              (stage.current.clientWidth - 32) / rect.width,
              (stage.current.clientHeight - 32) / rect.height,
              1.5,
            );
        engine.setScale(Math.max(0.1, ratio));
      }
    };
    const observer = new ResizeObserver(fit);
    if (stage.current) observer.observe(stage.current);
    const modes = new MutationObserver(fit);
    if (screen.current)
      modes.observe(screen.current.querySelector("canvas")!, {
        attributes: true,
        attributeFilter: ["width", "height"],
      });
    fit();
    return () => {
      observer.disconnect();
      modes.disconnect();
    };
  }, [engine, native, screen, state.width, state.height]);
  useEffect(() => {
    const release = (event: KeyboardEvent) => {
      if (
        event.code === "Escape" &&
        ((event.ctrlKey && event.altKey) || document.pointerLockElement)
      ) {
        event.preventDefault();
        event.stopImmediatePropagation();
        engine.setInput(false);
        setFocused(false);
        document.exitPointerLock?.();
        screen.current?.blur();
      }
    };
    const lost = () => {
      if (!document.pointerLockElement) {
        engine.setInput(false);
        setFocused(false);
      }
    };
    const blur = () => {
      engine.setInput(false);
      setFocused(false);
    };
    window.addEventListener("keydown", release, true);
    window.addEventListener("blur", blur);
    document.addEventListener("pointerlockchange", lost);
    return () => {
      window.removeEventListener("keydown", release, true);
      window.removeEventListener("blur", blur);
      document.removeEventListener("pointerlockchange", lost);
    };
  }, [engine, screen]);
  return (
    <div ref={stage} className={`display-stage ${native ? "native" : ""}`}>
      <div
        className={`guest-screen ${focused ? "input-active" : ""}`}
        ref={screen}
        tabIndex={0}
        aria-label="Linux guest display. Click to send keyboard input. Release with Control Alt Escape."
        onPointerDown={() => {
          if (state.status !== "paused") {
            engine.setInput(true);
            setFocused(true);
            screen.current?.focus();
          }
        }}
        onFocus={() => {
          if (state.status !== "paused") {
            engine.setInput(true);
            setFocused(true);
          }
        }}
        onBlur={() => {
          if (!document.pointerLockElement) {
            engine.setInput(false);
            setFocused(false);
          }
        }}
        onContextMenu={(e) => e.preventDefault()}
      >
        <div
          style={{
            whiteSpace: "pre",
            font: "14px monospace",
            lineHeight: "14px",
          }}
        />
        <canvas style={{ display: "none" }} />
      </div>
    </div>
  );
}
