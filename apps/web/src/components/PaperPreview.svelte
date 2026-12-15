<script lang="ts">
  import { untrack } from "svelte";
  import Card from "./ui/Card.svelte";
  import { playback } from "../lib/playback.svelte";
  import { session } from "../lib/session.svelte";
  import { drawPageBase, PAGE_WIDTH_MM, PAGE_HEIGHT_MM, PIXELS_PER_MM } from "../lib/paper";

  let { canvas = $bindable() }: { canvas?: HTMLCanvasElement } = $props();

  function mountPage(page: HTMLCanvasElement) {
    const context = page.getContext("2d")!;
    const clear = () => drawPageBase(context, session.drawing, session.showTravel);
    untrack(() => {
      clear();
      playback.addSurface({ context, clear, refresh: () => {} });
    });
  }
</script>

<Card title="On paper" step={3} done={!!session.drawing}>
  {#snippet meta()}<span class="tag">{PAGE_WIDTH_MM} × {PAGE_HEIGHT_MM} mm{session.drawing?.rotated ? " · landscape" : ""}</span>{/snippet}
  <div class="shell">
    <div class="sheet">
      <canvas bind:this={canvas} width={PAGE_WIDTH_MM * PIXELS_PER_MM} height={PAGE_HEIGHT_MM * PIXELS_PER_MM} {@attach mountPage}></canvas>
      {#if !session.drawing}<div class="empty">The drawing will appear here</div>{/if}
    </div>
  </div>
  <div class="legend">
    <span><i style:background="#d9d9d9"></i>Planned path</span>
    <span><i style:background="#151515"></i>Simulated ink</span>
    {#if session.showTravel}<span><i style:background="rgba(230,70,60,.7)"></i>Pen-up travel</span>{/if}
  </div>
</Card>

<style>
  .shell { background:var(--sunken); border-radius:var(--r); padding:14px; }
  .sheet { position:relative; background:#fff; border-radius:6px; box-shadow:0 0 0 1px var(--line); overflow:hidden; }
  canvas { width:100%; display:block; }
  .empty { position:absolute; inset:0; display:grid; place-items:center; color:var(--dim); font-size:13px; text-align:center; padding:20px; pointer-events:none; }
  .legend { display:flex; gap:14px; color:var(--muted); font-size:11.5px; flex-wrap:wrap; }
  .legend i { display:inline-block; width:14px; height:3px; border-radius:2px; vertical-align:middle; margin-right:5px; }
  .tag { font-size:11px; font-weight:600; padding:2px 8px; border-radius:999px; background:var(--sunken); color:var(--text-2); }
</style>
