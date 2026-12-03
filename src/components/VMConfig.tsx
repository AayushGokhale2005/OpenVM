import { useState } from "react";
import {
  Check,
  Cpu,
  Play,
  ChevronDown,
  Monitor,
  LockKeyhole,
} from "lucide-react";
import type { VMConfig as Config } from "../engine/types";
export function VMConfig({ onLaunch }: { onLaunch: (config: Config) => void }) {
  const [memory, setMemory] = useState<128 | 256 | 512>(256);
  const [name, setName] = useState("My Linux machine");
  const [relay, setRelay] = useState(
    import.meta.env.VITE_NETWORK_RELAY_URL ||
      "wisps://wisp.mercurywork.shop/v86/",
  );
  return (
    <form
      id="configuration"
      className="config-panel"
      onSubmit={(event) => {
        event.preventDefault();
        onLaunch({
          name: name.trim() || "My Linux machine",
          memory,
          os: "dsl",
          relay,
        });
      }}
    >
      <div className="config-heading">
        <div>
          <h2>Your next little sandbox.</h2>
          <p>A fresh Linux desktop, ready to make your own.</p>
        </div>
        <span className="config-icon">
          <Monitor size={22} strokeWidth={1.5} />
        </span>
      </div>
      <div className="config-body">
        <label className="field-label" htmlFor="os">
          Operating system
        </label>
        <div className="os-choice">
          <div className="os-icon">
            <Monitor size={22} strokeWidth={1.5} />
          </div>
          <div>
            <strong>Linux Desktop</strong>
            <span>Damn Small Linux · 32-bit x86</span>
          </div>
          <div className="os-select">
            <select id="os" aria-label="Operating system" defaultValue="dsl">
              <option value="dsl">Linux Desktop</option>
            </select>
            <Check size={16} />
            <ChevronDown size={14} />
          </div>
        </div>
        <div className="config-fields">
          <fieldset>
            <legend>
              Memory <span className="field-hint">RAM</span>
            </legend>
            <div className="memory-options">
              {([128, 256, 512] as const).map((value) => (
                <button
                  key={value}
                  type="button"
                  aria-pressed={memory === value}
                  onClick={() => setMemory(value)}
                  className={memory === value ? "selected" : ""}
                >
                  {value} MB
                  {value === 256 && (
                    <span className="recommended-dot" title="Recommended" />
                  )}
                </button>
              ))}
            </div>
            <p className="input-hint">
              <Cpu size={12} />{" "}
              {memory === 256
                ? "Recommended for this desktop"
                : memory === 128
                  ? "Lightest memory footprint"
                  : "More room for guest applications"}
            </p>
          </fieldset>
          <div className="name-field">
            <label htmlFor="session-name">
              Session name <span className="field-hint">Optional</span>
            </label>
            <input
              id="session-name"
              value={name}
              maxLength={48}
              onChange={(e) => setName(e.target.value)}
              autoComplete="off"
              placeholder="My Linux machine"
            />
            <p className="input-hint">Just for this session.</p>
          </div>
        </div>
        <details className="network-settings">
          <summary>
            Internet connection <span>Public relay</span>
          </summary>
          <label htmlFor="network-relay">Network relay URL</label>
          <input
            id="network-relay"
            value={relay}
            onChange={(e) => setRelay(e.target.value)}
            required
            pattern="(wisps?|wss?)://.+"
          />
          <p>
            Internet traffic passes through this relay. The Linux machine still
            runs locally. You can use your own compatible v86 relay.
          </p>
        </details>
      </div>
      <div className="config-bottom">
        <span>
          <LockKeyhole size={14} />
          Local compute · Internet via relay
        </span>
        <button className="button primary" type="submit">
          <Play size={14} fill="currentColor" /> Launch Linux
        </button>
      </div>
    </form>
  );
}
