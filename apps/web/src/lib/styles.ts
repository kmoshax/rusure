import type { Style } from "./types";

export const STYLES: { value: Style; name: string; hint: string; icon: string }[] = [
  { value: "hatch", name: "Hatch", hint: "Shading", icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 12l8-8M4 20L20 4M12 20l8-8M4 4l16 16"/></svg>' },
];

export const styleName = (mode: string) => STYLES.find((s) => s.value === mode)?.name ?? mode;
