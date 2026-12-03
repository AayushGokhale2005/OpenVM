import { V86Engine } from "./V86Engine";
// One owner per workspace. No global instance or persisted guest state.
export class VMManager {
  readonly engine = new V86Engine();
  dispose() {
    return this.engine.destroy();
  }
}
