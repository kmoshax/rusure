import type { Point } from "./types";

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
