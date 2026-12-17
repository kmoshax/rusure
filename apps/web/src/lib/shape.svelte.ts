import { DEFAULT_GEOMETRY, type Geometry } from "./geometry";

const STORAGE_KEY = "rusure.geometry";

function load(): Geometry {
  try {
    const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "null");
    if (saved && Object.keys(DEFAULT_GEOMETRY).every((key) => typeof saved[key] === "number")) return saved;
  } catch {}
  return { ...DEFAULT_GEOMETRY };
}

class RobotShape {
  current = $state<Geometry>(load());

  set(next: Geometry) {
    this.current = { ...next };
    localStorage.setItem(STORAGE_KEY, JSON.stringify(this.current));
  }
}

/** The shape the simulation uses now. */
export const shape = new RobotShape();
