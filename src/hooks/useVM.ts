import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import { VMManager } from "../engine/VMManager";
import type { VMConfig } from "../engine/types";
export function useVM(config: VMConfig) {
  const [manager] = useState(() => new VMManager());
  const screen = useRef<HTMLDivElement>(null);
  const state = useSyncExternalStore(
    manager.engine.subscribe,
    manager.engine.getSnapshot,
  );
  useEffect(() => {
    if (screen.current) void manager.engine.initialize(config, screen.current);
    return () => {
      void manager.dispose();
    };
  }, [manager, config]);
  return { engine: manager.engine, screen, state };
}
