import { session } from "./session.svelte";
import { playback } from "./playback.svelte";
import { source, captureFrame, type SourceMedia } from "./source.svelte";
import { toast } from "./toasts.svelte";
import { createEngine } from "./engine/engine";
import { splitStrokes } from "./paper";
import { pingRobot, postStrokes } from "./robot";
import { shape } from "./shape.svelte";

const ENGINE_POLL_MS = 200;

const engine = createEngine({
  onReady() {
    session.engineReady = true;
  },
  onError(error) {
    session.busy = false;
    if (!session.engineReady) session.engineFailed = true;
    toast("Error: " + error, true);
  },
  onDrawing(drawing) {
    session.busy = false;
    session.drawing = { ...drawing, strokes: splitStrokes(drawing) };
    playback.restart();
  },
  onSimulation(sim) {
    if (session.drawing) session.drawing = { ...session.drawing, sim };
    playback.restart();
    toast("Simulation updated");
  },
});

export const canCapture = () => session.engineReady && source.ready;

export function drawPicture(element: SourceMedia | null) {
  if (!session.engineReady || !element) return;
  const frame = captureFrame(element);
  if (!frame) return;
  session.busy = true;
  engine.draw({ ...frame, mode: session.style, servo: session.servo, compensate: session.compensate, geometry: { ...shape.current } });
}

export function captureAndDraw() {
  if (canCapture()) drawPicture(source.media);
}

export function redrawWithStyle() {
  if (source.media && session.drawing) drawPicture(source.media);
}

export function resimulate() {
  if (session.drawing) engine.resimulate(session.drawing.plan, session.drawing.geometry, session);
}

export async function sendToRobot() {
  if (!session.drawing) return;
  await postStrokes(session.drawing.strokes);
  session.robotOnline = true;
}

export function loadPictureUrl(url: string) {
  source.loadUrl(url, (img) => {
    const drawWhenReady = () => (session.engineReady ? drawPicture(img) : setTimeout(drawWhenReady, ENGINE_POLL_MS));
    drawWhenReady();
  });
}

source.onPicture = drawPicture;

const ROBOT_PING_MS = 4000;
async function watchRobot() {
  session.robotOnline = await pingRobot();
  setTimeout(watchRobot, ROBOT_PING_MS);
}
watchRobot();
