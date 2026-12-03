import { LoaderCircle, TriangleAlert } from "lucide-react";
import type { VMSnapshot } from "../engine/types";
export function BootScreen({
  state,
  onRetry,
}: {
  state: VMSnapshot;
  onRetry: () => void;
}) {
  if (!["loading", "initializing", "error"].includes(state.status)) return null;
  const error = state.status === "error";
  return (
    <div className="boot-overlay" role={error ? "alert" : "status"}>
      <div className="boot-content">
        {error ? (
          <TriangleAlert size={28} />
        ) : (
          <LoaderCircle className="spin" size={28} />
        )}
        <h2>
          {error
            ? "Linux couldn’t start"
            : state.status === "initializing"
              ? "Preparing your machine"
              : "Loading your machine"}
        </h2>
        <p>{error ? state.error : state.message}</p>
        {!error && state.total > 0 && (
          <>
            <progress max={state.total} value={state.loaded} />
            <span className="mono">
              {(state.loaded / 1048576).toFixed(1)} /{" "}
              {(state.total / 1048576).toFixed(1)} MB
            </span>
          </>
        )}
        {error ? (
          <button className="button primary" onClick={onRetry}>
            Retry session
          </button>
        ) : (
          <small>Assets download once. Linux runs on this device.</small>
        )}
      </div>
    </div>
  );
}
