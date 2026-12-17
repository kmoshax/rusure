<script lang="ts">
  import { untrack } from "svelte";
  import Card from "./ui/Card.svelte";
  import OutputView from "./OutputView.svelte";
  import { playback } from "../lib/playback.svelte";
  import { session } from "../lib/session.svelte";
  import { shape } from "../lib/shape.svelte";
  import { drawPageBase, PAGE_WIDTH_MM, PAGE_HEIGHT_MM, PIXELS_PER_MM } from "../lib/paper";

  let { canvas = $bindable() }: { canvas?: HTMLCanvasElement } = $props();
  let outputOpen = $state(false);
  /** The real size on paper: the page is shrunk to fit what the arms reach. */
  const drawnSize = $derived.by(() => {
    const k = (session.drawing?.geometry ?? shape.current).k;
    return `${(PAGE_WIDTH_MM * k).toFixed(0)} × ${(PAGE_HEIGHT_MM * k).toFixed(0)} mm`;
  });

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
  {#snippet meta()}
    <span class="meta">
      <span class="tag">{drawnSize}{session.drawing?.rotated ? " · landscape" : ""}</span>
      <button class="iconbtn small" disabled={!session.drawing} title="See the drawing alone" aria-label="See the drawing alone" onclick={() => (outputOpen = true)}><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7"/></svg></button>
    </span>
  {/snippet}
  <div class="shell">
    <div class="sheet" role="button" tabindex="-1" title={session.drawing ? "Click to see the drawing alone" : undefined} class:clickable={!!session.drawing} onclick={() => session.drawing && (outputOpen = true)} onkeydown={() => {}}>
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

<OutputView bind:open={outputOpen} />

<style>
  .shell { background:var(--sunken); border-radius:var(--r); padding:14px; }
  .sheet { position:relative; background:#fff; border-radius:6px; box-shadow:0 0 0 1px var(--line); overflow:hidden; }
  canvas { width:100%; display:block; }
  .empty { position:absolute; inset:0; display:grid; place-items:center; color:var(--dim); font-size:13px; text-align:center; padding:20px; pointer-events:none; }
  .legend { display:flex; gap:14px; color:var(--muted); font-size:11.5px; flex-wrap:wrap; }
  .legend i { display:inline-block; width:14px; height:3px; border-radius:2px; vertical-align:middle; margin-right:5px; }
  .meta { display:flex; align-items:center; gap:6px; }
  .small { width:28px; height:28px; }
  .clickable { cursor:zoom-in; }
  .tag { font-size:11px; font-weight:600; padding:2px 8px; border-radius:999px; background:var(--sunken); color:var(--text-2); }
</style>
