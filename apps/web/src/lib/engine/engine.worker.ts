import init, { draw_squint, plan, simulate } from "./pkg/wasm.js";
import type { EngineDrawing, Frame, ServoModel, SimulationSettings, Style } from "../types";
import { toArray, type Geometry } from "../geometry";

export type DrawRequest = Frame & SimulationSettings & { mode: Style; geometry: Geometry };

export type WorkerRequest =
  | ({ type: "draw"; id: number } & DrawRequest)
  | ({ type: "resim"; plan: Float32Array; geometry: Geometry } & SimulationSettings);

export type WorkerReply =
  | { type: "ready" }
  | { type: "error"; error: string }
  | ({ type: "drawing"; id: number } & EngineDrawing)
  | { type: "sim"; sim: Float32Array };

const SIMULATION_SEED = 1;

const reply = (message: WorkerReply) => postMessage(message);
const totalTime = (planned: Float32Array) => planned[planned.length - 4];
const simulatePlan = (planned: Float32Array, servo: ServoModel, compensate: boolean, geometry: Geometry) =>
  simulate(planned, servo, compensate, SIMULATION_SEED, toArray(geometry));

const ready = (async () => {
  await init();
  reply({ type: "ready" });
})().catch((error) => reply({ type: "error", error: String(error) }));

function draw({ id, rgba, w, h, mode, servo, compensate, geometry }: { id: number } & DrawRequest) {
  const start = performance.now();
  const bytes = new Uint8Array(rgba.buffer, rgba.byteOffset, rgba.length);
  const drawing = draw_squint(bytes, w, h, mode);
  const ms = performance.now() - start;
  const { pts, lens } = drawing;
  const shape = toArray(geometry);
  const fast = plan(pts, lens, true, shape), naive = plan(pts, lens, false, shape);
  reply({
    type: "drawing", id, mode: drawing.mode, geometry, rotated: drawing.rotated, pts, lens,
    plan: fast, sim: simulatePlan(fast, servo, compensate, geometry),
    tFast: totalTime(fast), tNaive: totalTime(naive), ms,
  });
  drawing.free();
}

onmessage = async ({ data }: MessageEvent<WorkerRequest>) => {
  await ready;
  try {
    if (data.type === "draw") draw(data);
    else reply({ type: "sim", sim: simulatePlan(data.plan, data.servo, data.compensate, data.geometry) });
  } catch (error) {
    reply({ type: "error", error: String(error) });
  }
};
