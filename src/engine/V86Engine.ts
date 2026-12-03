import type { V86 as V86Instance, V86Options } from "v86";
import type { VMEngine } from "./VMEngine";
import type { VMConfig, VMSnapshot } from "./types";
import { operatingSystems } from "../config/operatingSystems";
declare global {
  interface Window {
    V86: new (options: V86Options) => V86Instance;
  }
}
type Asset = { url: string; bytes: number; sha256: string };
export class V86Engine implements VMEngine {
  private vm?: V86Instance;
  private config?: VMConfig;
  private screen?: HTMLElement;
  private controller = new AbortController();
  private urls: string[] = [];
  private listeners = new Set<(s: VMSnapshot) => void>();
  private initializing = false;
  private releasingInput = false;
  private task?: Promise<void>;
  private state: VMSnapshot = {
    status: "loading",
    message: "Loading VM assets",
    loaded: 0,
    total: 0,
    width: 800,
    height: 600,
  };
  getSnapshot = () => this.state;
  subscribe = (listener: (s: VMSnapshot) => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };
  private update(patch: Partial<VMSnapshot>) {
    this.state = { ...this.state, ...patch };
    this.listeners.forEach((fn) => fn(this.state));
  }
  private blob(data: ArrayBuffer, type: string) {
    const url = URL.createObjectURL(new Blob([data], { type }));
    this.urls.push(url);
    return url;
  }
  private async load(asset: Asset) {
    const response = await fetch(asset.url, {
      signal: this.controller.signal,
      cache: "force-cache",
    });
    if (!response.ok || !response.body)
      throw Error(
        `Cannot load ${asset.url} (HTTP ${response.status}). Run npm run setup:vm.`,
      );
    const reader = response.body.getReader();
    const chunks: Uint8Array[] = [];
    let count = 0;
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      chunks.push(value);
      count += value.length;
      this.update({
        loaded: this.state.loaded + value.length,
        message: `Downloading ${asset.url.split("?")[0].split("/").pop()}`,
      });
    }
    const buffer = new Uint8Array(count);
    let offset = 0;
    for (const chunk of chunks) {
      buffer.set(chunk, offset);
      offset += chunk.length;
    }
    const digest = Array.from(
      new Uint8Array(await crypto.subtle.digest("SHA-256", buffer)),
    )
      .map((n) => n.toString(16).padStart(2, "0"))
      .join("");
    if (digest !== asset.sha256)
      throw Error(
        `Integrity check failed for ${asset.url}. Run npm run setup:vm and clear the browser cache.`,
      );
    return buffer.buffer;
  }
  initialize(config: VMConfig, screen: HTMLElement): Promise<void> {
    if (this.task) return this.task;
    if (this.vm) return Promise.resolve();
    this.task = this.initializeImpl(config, screen).finally(() => {
      this.task = undefined;
    });
    return this.task;
  }
  private async initializeImpl(config: VMConfig, screen: HTMLElement) {
    if (this.initializing || this.vm) return;
    this.initializing = true;
    this.config = config;
    this.screen = screen;
    this.controller = new AbortController();
    try {
      const os = operatingSystems.find((os) => os.id === config.os);
      if (!os) throw Error("Unsupported operating system");
      const response = await fetch(os.manifest, {
        signal: this.controller.signal,
      });
      if (
        !response.ok ||
        !response.headers.get("content-type")?.includes("json")
      )
        throw Error("VM assets are missing. Run npm run setup:vm, then retry.");
      const manifest = (await response.json()) as Record<string, Asset> & {
        iso: Asset[];
      };
      const assets = [
        manifest["emulator/libv86.js"],
        manifest["emulator/v86.wasm"],
        manifest["bios/seabios.bin"],
        manifest["bios/vgabios.bin"],
        ...manifest.iso,
      ];
      this.update({
        status: "loading",
        loaded: 0,
        total: assets.reduce((sum, a) => sum + a.bytes, 0),
        error: undefined,
      });
      const buffers = await Promise.all(assets.map((a) => this.load(a)));
      this.controller.signal.throwIfAborted();
      if (!window.V86)
        await new Promise<void>((resolve, reject) => {
          const script = document.createElement("script");
          script.src = this.blob(buffers[0], "text/javascript");
          script.onload = () => {
            script.remove();
            resolve();
          };
          script.onerror = () => {
            script.remove();
            reject(Error("Cannot load v86 emulator"));
          };
          document.head.append(script);
        });
      this.controller.signal.throwIfAborted();
      const parts = buffers.slice(4);
      const iso = new Uint8Array(
        parts.reduce((sum, p) => sum + p.byteLength, 0),
      );
      let offset = 0;
      for (const part of parts) {
        iso.set(new Uint8Array(part), offset);
        offset += part.byteLength;
      }
      this.update({
        status: "initializing",
        message: "Initializing x86 hardware",
      });
      this.vm = new window.V86({
        wasm_path: this.blob(buffers[1], "application/wasm"),
        bios: { buffer: buffers[2] },
        vga_bios: { buffer: buffers[3] },
        cdrom: { buffer: iso.buffer },
        memory_size: config.memory * 1024 * 1024,
        vga_memory_size: 16 * 1024 * 1024,
        screen_container: screen,
        autostart: false,
        disable_speaker: true,
        disable_keyboard: false,
        boot_order: 0x213,
        net_device: { type: "ne2k", relay_url: config.relay },
      });
      await new Promise<void>((resolve, reject) => {
        const timer = setTimeout(
          () =>
            reject(
              Error("Emulator initialization timed out. Retry the session."),
            ),
          30000,
        );
        this.controller.signal.addEventListener(
          "abort",
          () => {
            clearTimeout(timer);
            reject(new DOMException("Aborted", "AbortError"));
          },
          { once: true },
        );
        this.vm!.add_listener("emulator-ready", () => {
          clearTimeout(timer);
          resolve();
        });
      });
      this.controller.signal.throwIfAborted();
      this.vm.keyboard_set_enabled(false);
      this.vm.add_listener("screen-set-size", ([width, height]) => {
        this.update({
          width,
          height,
          status: "graphics",
          message: "Graphical video mode active — guest may still be starting",
        });
      });
      await this.start();
    } catch (error) {
      if (!this.controller.signal.aborted) {
        this.controller.abort();
        this.update({
          status: "error",
          message: "Unable to start Linux",
          error: error instanceof Error ? error.message : String(error),
        });
        await this.release();
      }
    } finally {
      this.initializing = false;
    }
  }
  async start() {
    this.update({
      status: "booting",
      message: "Booting Linux — the screen below is live guest output",
    });
    await this.vm?.run();
  }
  async pause() {
    await this.vm?.stop();
    this.setInput(false);
    this.update({ status: "paused", message: "Execution paused" });
  }
  async resume() {
    await this.vm?.run();
    this.update({
      status: this.state.width > 800 ? "graphics" : "booting",
      message: "Execution resumed",
    });
  }
  async restart() {
    const config = this.config,
      screen = this.screen;
    await this.destroy();
    if (config && screen) {
      screen.querySelector("div")?.replaceChildren();
      const canvas = screen.querySelector("canvas");
      if (canvas) {
        canvas.width = 0;
        canvas.height = 0;
        canvas.style.display = "none";
      }
      await this.initialize(config, screen);
    }
  }
  setScale(scale: number) {
    this.vm?.screen_set_scale(scale, scale);
  }
  setInput(enabled: boolean) {
    if (!enabled && !this.releasingInput) {
      this.releasingInput = true;
      window.dispatchEvent(new Event("blur"));
      this.releasingInput = false;
    }
    this.vm?.keyboard_set_enabled(enabled);
    this.vm?.mouse_set_enabled(enabled);
  }
  async captureMouse() {
    await this.vm?.lock_mouse();
    this.setInput(true);
  }
  sendText(text: string) {
    this.vm?.keyboard_send_text(text);
  }
  private async release() {
    if (this.vm) {
      await this.vm.destroy();
      this.vm = undefined;
    }
    this.urls.forEach(URL.revokeObjectURL);
    this.urls = [];
  }
  async destroy() {
    this.controller.abort();
    await this.task?.catch(() => {});
    if (document.pointerLockElement) document.exitPointerLock();
    await this.release();
    this.update({ status: "stopped", message: "Session discarded" });
  }
}
