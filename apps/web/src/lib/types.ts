import type { Geometry } from "./geometry";

export type Style = "hatch";
export type ServoModel = "sg90" | "mg90s" | "ideal";
export type Point = [number, number];

export interface Frame {
  rgba: Uint8ClampedArray;
  w: number;
  h: number;
}

export interface SimulationSettings {
  servo: ServoModel;
  compensate: boolean;
}

export interface EngineDrawing {
  mode: string;
  /** robot shape this drawing was planned for */
  geometry: Geometry;
  rotated: boolean;
  pts: Float32Array;
  lens: Uint32Array;
  plan: Float32Array;
  sim: Float32Array;
  tFast: number;
  tNaive: number;
  ms: number;
}

export interface Drawing extends EngineDrawing {
  strokes: Point[][];
}
