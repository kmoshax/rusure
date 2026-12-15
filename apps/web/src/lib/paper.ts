import type { Drawing, Point } from "./types";

export interface PaperSurface {
  context: CanvasRenderingContext2D;
  clear(): void;
  refresh(): void;
}

export const PAGE_WIDTH_MM = 74;
export const PAGE_HEIGHT_MM = 90;
export const PIXELS_PER_MM = 8;
export const INK_WIDTH_MM = 0.4;
export const PLAN_STRIDE = 4;

const INK_COLOR = "#151515";
const PLANNED_PATH_COLOR = "#dcdcdc";
const TRAVEL_COLOR = "rgba(230,70,60,.55)";

// Robot frame <-> page, same as the Rust Machine.
const robotToPage = (x: number, y: number): Point => [y - 25, x + 45];
export const pageToRobot = (u: number, v: number): Point => [v - 45, u + 25];

export function splitStrokes({ pts, lens }: { pts: Float32Array; lens: Uint32Array }): Point[][] {
  const strokes: Point[][] = [];
  let point = 0;
  for (const length of lens) {
    const stroke: Point[] = [];
    for (let k = 0; k < length; k++, point++) stroke.push([pts[2 * point], pts[2 * point + 1]]);
    strokes.push(stroke);
  }
  return strokes;
}

export function drawSimulatedInk(context: CanvasRenderingContext2D, drawing: Drawing, fromStep: number, toStep: number) {
  const { plan, sim } = drawing;
  context.strokeStyle = INK_COLOR;
  context.lineWidth = INK_WIDTH_MM * PIXELS_PER_MM;
  context.lineCap = context.lineJoin = "round";
  context.beginPath();
  for (let i = Math.max(fromStep, 1); i < toStep; i++) {
    const penDown = plan[4 * i + 3] && plan[4 * i - 1];
    if (penDown && !isNaN(sim[4 * i]) && !isNaN(sim[4 * i - 4])) {
      const from = robotToPage(sim[4 * i - 4], sim[4 * i - 3]), to = robotToPage(sim[4 * i], sim[4 * i + 1]);
      context.moveTo(from[0] * PIXELS_PER_MM, from[1] * PIXELS_PER_MM);
      context.lineTo(to[0] * PIXELS_PER_MM, to[1] * PIXELS_PER_MM);
    }
  }
  context.stroke();
}

export function drawPageBase(context: CanvasRenderingContext2D, drawing: Drawing | null, showTravel: boolean) {
  const { width, height } = context.canvas;
  context.fillStyle = "#fff";
  context.fillRect(0, 0, width, height);
  if (!drawing) return;
  context.strokeStyle = PLANNED_PATH_COLOR;
  context.lineWidth = 1.2;
  context.lineCap = context.lineJoin = "round";
  for (const stroke of drawing.strokes) {
    context.beginPath();
    stroke.forEach((p, i) => (i ? context.lineTo(p[0] * PIXELS_PER_MM, p[1] * PIXELS_PER_MM) : context.moveTo(p[0] * PIXELS_PER_MM, p[1] * PIXELS_PER_MM)));
    context.stroke();
  }
  if (!showTravel) return;
  context.strokeStyle = TRAVEL_COLOR;
  context.lineWidth = 1;
  context.beginPath();
  let last = robotToPage(drawing.plan[1], drawing.plan[2]);
  for (const stroke of drawing.strokes) {
    context.moveTo(last[0] * PIXELS_PER_MM, last[1] * PIXELS_PER_MM);
    context.lineTo(stroke[0][0] * PIXELS_PER_MM, stroke[0][1] * PIXELS_PER_MM);
    last = stroke[stroke.length - 1];
  }
  context.stroke();
}
