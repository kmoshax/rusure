export type Style = "auto" | "portrait" | "graphic" | "picture";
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
