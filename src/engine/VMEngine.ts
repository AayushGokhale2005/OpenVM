import type { VMConfig, VMSnapshot } from "./types";
export interface VMEngine {
  initialize(config: VMConfig, screen: HTMLElement): Promise<void>;
  start(): Promise<void>;
  pause(): Promise<void>;
  resume(): Promise<void>;
  restart(): Promise<void>;
  destroy(): Promise<void>;
  setScale(scale: number): void;
  setInput(enabled: boolean): void;
  captureMouse(): Promise<void>;
  sendText(text: string): void;
  subscribe(listener: (state: VMSnapshot) => void): () => void;
  getSnapshot(): VMSnapshot;
}
