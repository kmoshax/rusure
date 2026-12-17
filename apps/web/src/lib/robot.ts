import type { Point } from "./types";
import type { Geometry } from "./geometry";

export const ROBOT_URL = "http://192.168.71.1";

// Firmware POST /api/draw (CORS allowed): one stroke per line, "u,v u,v ..." in page mm.
const strokesToBody = (strokes: Point[][]) => strokes.map((s) => s.map((p) => p[0].toFixed(1) + "," + p[1].toFixed(1)).join(" ")).join("\n") + "\n";

export async function postStrokes(strokes: Point[][]) {
  const response = await fetch(ROBOT_URL + "/api/draw", { method: "POST", headers: { "Content-Type": "text/plain" }, body: strokesToBody(strokes) });
  const reply = await response.json().catch(() => ({}));
  if (!response.ok) throw new Error(reply.error || "HTTP " + response.status);
}

/** True when the robot answers on its Wi-Fi. */
export async function pingRobot(): Promise<boolean> {
  try {
    const response = await fetch(ROBOT_URL + "/api?cmd=state", { signal: AbortSignal.timeout(2500), cache: "no-store" });
    return response.ok;
  } catch {
    return false;
  }
}

/** The robot's answer to every /api call (only the parts the app reads). */
export interface RobotState {
  area: [number, number];
  l1?: number;
  l2?: number;
  l3: number;
  speed: number;
  missing: string[];
  msg: string;
}

/** One firmware command, e.g. robotCommand("goto", { u: 10, v: 20 }). Throws with the robot's own error text. */
export async function robotCommand(cmd: string, args: Record<string, number | string> = {}): Promise<RobotState> {
  const query = new URLSearchParams({ cmd, ...Object.fromEntries(Object.entries(args).map(([k, v]) => [k, String(v)])) });
  const response = await fetch(`${ROBOT_URL}/api?${query}`, { signal: AbortSignal.timeout(4000), cache: "no-store" });
  const reply = await response.json().catch(() => ({}));
  if (!response.ok || reply.error) throw new Error(reply.error || "HTTP " + response.status);
  return reply;
}

/** Servos must be powered before they move; the robot ignores this while it is drawing. */
export async function robotMove(cmd: string, args: Record<string, number | string> = {}) {
  await robotCommand("enable", { v: 1 });
  return robotCommand(cmd, args);
}

export const geometryOf = (state: RobotState, fallback: Geometry): Geometry => ({
  l1: state.l1 ?? fallback.l1,
  l2: state.l2 ?? fallback.l2,
  l3: state.l3,
  y0: state.area[0],
  k: state.area[1],
});

export const saveGeometry = (g: Geometry) => robotCommand("area", { l1: g.l1, l2: g.l2, l3: g.l3, y0: g.y0, k: g.k });
