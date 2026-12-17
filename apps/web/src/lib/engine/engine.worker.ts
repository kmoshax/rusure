import init, { draw_squint, plan, simulate } from "./pkg/wasm.js";
import type { EngineDrawing, Frame, ServoModel, SimulationSettings, Style } from "../types";

export type DrawRequest = Frame & SimulationSettings & { mode: Style };

export type WorkerRequest =
  | ({ type: "draw"; id: number } & DrawRequest)
  | ({ type: "resim"; plan: Float32Array } & SimulationSettings);

export type WorkerReply =
  | { type: "ready" }
  | { type: "error"; error: string }
  | ({ type: "drawing"; id: number } & EngineDrawing)
  | { type: "sim"; sim: Float32Array };

const SIMULATION_SEED = 1;

const reply = (message: WorkerReply) => postMessage(message);
const totalTime = (planned: Float32Array) => planned[planned.length - 4];
const simulatePlan = (planned: Float32Array, servo: ServoModel, compensate: boolean) => simulate(planned, servo, compensate, SIMULATION_SEED);

const ready = (async () => {
  await init();
  reply({ type: "ready" });
})().catch((error) => reply({ type: "error", error: String(error) }));

function draw({ id, rgba, w, h, mode, servo, compensate }: { id: number } & DrawRequest) {
  const start = performance.now();
  const bytes = new Uint8Array(rgba.buffer, rgba.byteOffset, rgba.length);
  const drawing = draw_squint(bytes, w, h, mode);
  const ms = performance.now() - start;
  const { pts, lens } = drawing;
  const fast = plan(pts, lens, true), naive = plan(pts, lens, false);
  reply({
    type: "drawing", id, mode: drawing.mode, rotated: drawing.rotated, pts, lens,
    plan: fast, sim: simulatePlan(fast, servo, compensate),
    tFast: totalTime(fast), tNaive: totalTime(naive), ms,
  });
  drawing.free();
}

onmessage = async ({ data }: MessageEvent<WorkerRequest>) => {
  await ready;
  try {
    if (data.type === "draw") draw(data);
    else reply({ type: "sim", sim: simulatePlan(data.plan, data.servo, data.compensate) });
  } catch (error) {
    reply({ type: "error", error: String(error) });
  }
};
