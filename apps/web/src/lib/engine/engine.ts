import type { DrawRequest, WorkerReply } from "./engine.worker";
import type { EngineDrawing, SimulationSettings } from "../types";
import type { Geometry } from "../geometry";

interface EngineEvents {
  onReady(): void;
  onError(error: string): void;
  onDrawing(drawing: EngineDrawing): void;
  onSimulation(sim: Float32Array): void;
}

export function createEngine({ onReady, onDrawing, onSimulation, onError }: EngineEvents) {
  const worker = new Worker(new URL("./engine.worker.ts", import.meta.url), { type: "module" });
  let latestJob = 0;
  worker.onmessage = ({ data }: MessageEvent<WorkerReply>) => {
    if (data.type === "ready") onReady();
    else if (data.type === "error") onError(data.error);
    else if (data.type === "drawing" && data.id === latestJob) onDrawing(data);
    else if (data.type === "sim") onSimulation(data.sim);
  };
  return {
    draw: (request: DrawRequest) => worker.postMessage({ type: "draw", id: ++latestJob, ...request }),
    resimulate: (plan: Float32Array, geometry: Geometry, { servo, compensate }: SimulationSettings) => worker.postMessage({ type: "resim", plan, geometry, servo, compensate }),
  };
}
