import { PAGE_WIDTH_MM, PAGE_HEIGHT_MM, INK_WIDTH_MM } from "./paper";
import type { Drawing } from "./types";

const REVOKE_DELAY_MS = 1000;

function download(name: string, blob: Blob) {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(blob);
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), REVOKE_DELAY_MS);
}

export function downloadSvg(drawing: Drawing) {
  const paths = drawing.strokes.map((s) => `<path d="M${s.map((p) => p[0].toFixed(2) + " " + p[1].toFixed(2)).join("L")}"/>`).join("\n");
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${PAGE_WIDTH_MM}mm" height="${PAGE_HEIGHT_MM}mm" viewBox="0 0 ${PAGE_WIDTH_MM} ${PAGE_HEIGHT_MM}">
<g fill="none" stroke="#000" stroke-width="${INK_WIDTH_MM}" stroke-linecap="round" stroke-linejoin="round">
${paths}
</g></svg>`;
  download(`rusure-${drawing.mode}.svg`, new Blob([svg], { type: "image/svg+xml" }));
}

export function downloadPng(canvas: HTMLCanvasElement, drawing: Drawing) {
  canvas.toBlob((blob) => blob && download(`rusure-${drawing.mode}.png`, blob));
}
