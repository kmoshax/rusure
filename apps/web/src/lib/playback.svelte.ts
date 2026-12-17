import { session } from "./session.svelte";
import { drawSimulatedInk, PLAN_STRIDE, type PaperSurface } from "./paper";
import type { Drawing } from "./types";
import type { Twin } from "./twin/twin";
import { ik, type Geometry } from "./geometry";
import { shape } from "./shape.svelte";

export const SPEEDS = [1, 2, 4, 8, 16];
const DEFAULT_SPEED = 16;

const clamp = (value: number, low: number, high: number) => Math.max(low, Math.min(high, value));
const totalTimeOf = (drawing: Drawing) => drawing.plan[drawing.plan.length - PLAN_STRIDE];
const lastStepOf = (drawing: Drawing) => drawing.plan.length / PLAN_STRIDE - 1;

class Playback {
  time = $state(0);
  step = $state(0);
  playing = $state(false);
  speed = $state(DEFAULT_SPEED);
  penDown = $state(false);
  servoAngles = $state<[number, number] | null>(null);
  twin: Twin | null = null;
  private surfaces: PaperSurface[] = [];

  get totalTime() { return session.drawing ? totalTimeOf(session.drawing) : 0; }
  get finished() { return !!session.drawing && this.step >= lastStepOf(session.drawing); }

  addSurface(surface: PaperSurface) {
    this.surfaces.push(surface);
    this.refresh();
  }

  attachTwin(twin: Twin) {
    this.twin = twin;
    twin.setGeometry(session.drawing?.geometry ?? shape.current);
    this.addSurface(twin.paper);
  }

  /** Show a new robot shape in 3D before any drawing uses it. */
  showGeometry(geometry: Geometry) {
    this.twin?.setGeometry(geometry);
    if (!session.drawing) this.twin?.park();
  }

  /** Move the 3D pen by hand (calibration). Stops the playback; false if the arms cannot reach. */
  moveBy(geometry: Geometry, x: number, y: number, penDown: boolean): boolean {
    const angles = ik(geometry, x, y);
    if (!angles) return false;
    this.playing = false;
    this.twin?.setGeometry(geometry);
    this.twin?.pose(x, y, angles[0], angles[1], penDown, true);
    this.penDown = penDown;
    this.servoAngles = angles;
    return true;
  }

  private advanceStep(drawing: Drawing) {
    const plan = drawing.plan, last = lastStepOf(drawing);
    while (this.step < last && plan[PLAN_STRIDE * (this.step + 1)] <= this.time) this.step++;
  }

  private ink(drawing: Drawing, from: number, to: number) {
    for (const surface of this.surfaces) {
      drawSimulatedInk(surface.context, drawing, from, to);
      surface.refresh();
    }
  }

  private updatePose(drawing: Drawing, snap = false) {
    const { plan, sim } = drawing, i = PLAN_STRIDE * this.step;
    const x = sim[i], y = sim[i + 1], left = sim[i + 2], right = sim[i + 3], penDown = !!plan[i + 3];
    if (isNaN(x)) return;
    this.twin?.pose(x, y, left, right, penDown, snap);
    this.penDown = penDown;
    this.servoAngles = [left, right];
  }

  seek(target: number) {
    const drawing = session.drawing;
    if (!drawing) return;
    this.twin?.setGeometry(drawing.geometry);
    this.time = clamp(target, 0, totalTimeOf(drawing));
    this.step = 0;
    this.advanceStep(drawing);
    for (const surface of this.surfaces) surface.clear();
    this.ink(drawing, 1, this.step + 1);
    this.updatePose(drawing, true);
  }

  seekBy(seconds: number) { this.seek(this.time + seconds * this.speed); }
  refresh() { this.seek(this.time); }

  restart() {
    this.playing = true;
    this.seek(0);
  }

  togglePlay() {
    if (!session.drawing) return;
    if (this.finished) this.restart();
    else this.playing = !this.playing;
  }

  changeSpeed(direction: number) {
    this.speed = SPEEDS[clamp(SPEEDS.indexOf(this.speed) + direction, 0, SPEEDS.length - 1)];
  }

  tick(dt: number) {
    const drawing = session.drawing;
    if (!drawing || !this.playing) return;
    this.time += dt * this.speed;
    const from = this.step;
    this.advanceStep(drawing);
    if (this.step > from) this.ink(drawing, from + 1, this.step + 1);
    if (this.finished) this.playing = false;
    this.updatePose(drawing);
  }
}

export const playback = new Playback();
