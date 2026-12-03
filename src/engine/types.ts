export type VMStatus =
  | "loading"
  | "initializing"
  | "booting"
  | "graphics"
  | "paused"
  | "error"
  | "stopped";
export interface VMConfig {
  name: string;
  memory: 128 | 256 | 512;
  os: string;
  relay: string;
}
export interface VMSnapshot {
  status: VMStatus;
  message: string;
  loaded: number;
  total: number;
  width: number;
  height: number;
  error?: string;
}
export interface OSDefinition {
  id: string;
  name: string;
  distribution: string;
  manifest: string;
}
