import type { Style } from "./types";

export const STYLES: { value: Style; name: string; hint: string; icon: string }[] = [
  { value: "auto", name: "Auto", hint: "Picks the best fit", icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 3l1.9 5.1L19 10l-5.1 1.9L12 17l-1.9-5.1L5 10l5.1-1.9z"/></svg>' },
  { value: "portrait", name: "Portrait", hint: "Faces, line-art", icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0 1 16 0"/></svg>' },
  { value: "graphic", name: "Graphic", hint: "Logos, lettering", icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 7V5h16v2M9 19h6M12 5v14"/></svg>' },
  { value: "picture", name: "Scene", hint: "Whole photo", icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 20l6-9 4 6 3-4 5 7z"/><circle cx="17" cy="6" r="2"/></svg>' },
];

export const styleName = (mode: string) => STYLES.find((s) => s.value === mode)?.name ?? mode;
