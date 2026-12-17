<script lang="ts">
  import Segmented from "./ui/Segmented.svelte";
  import { session } from "../lib/session.svelte";
  import { drawOutput, PAGE_WIDTH_MM, PAGE_HEIGHT_MM, PIXELS_PER_MM } from "../lib/paper";
  import { downloadPng } from "../lib/export";
  import { ICON } from "../lib/icons";

  let { open = $bindable(false) }: { open?: boolean } = $props();

  /** Sharper than the small preview: the big view fills most of the screen. */
  const SCALE = 2;
  type Ink = "robot" | "clean";
  const INKS: { value: Ink; label: string }[] = [
    { value: "robot", label: "Robot ink" },
    { value: "clean", label: "Clean lines" },
  ];

  let ink = $state<Ink>("robot");
  let squint = $state(false);
  let canvas = $state<HTMLCanvasElement>();

  $effect(() => {
    const drawing = session.drawing;
    if (open && canvas && drawing) drawOutput(canvas.getContext("2d")!, drawing, ink === "robot", SCALE);
  });

  function onKey(e: KeyboardEvent) {
    if (!open) return;
    if (e.key === "Escape") { open = false; e.stopPropagation(); }
    else if (e.key.toLowerCase() === "s" && !e.ctrlKey && !e.metaKey) squint = !squint;
  }
</script>

<svelte:window onkeydown={onKey} />

{#if open && session.drawing}
  <div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && (open = false)}>
    <div class="bar">
      <Segmented options={INKS} value={ink} onselect={(v) => (ink = v)} />
      <button class="btn" class:on={squint} title="Blur it like squinting (S)" onclick={() => (squint = !squint)}>Squint</button>
      <button class="btn" onclick={() => canvas && session.drawing && downloadPng(canvas, session.drawing)}>{@html ICON.download}PNG</button>
      <button class="iconbtn" title="Close (Esc)" aria-label="Close" onclick={() => (open = false)}><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M6 6l12 12M18 6L6 18"/></svg></button>
    </div>
    <canvas bind:this={canvas} class:squint width={PAGE_WIDTH_MM * PIXELS_PER_MM * SCALE} height={PAGE_HEIGHT_MM * PIXELS_PER_MM * SCALE}></canvas>
  </div>
{/if}

<style>
  .backdrop { position:fixed; inset:0; z-index:12; background:rgba(21,21,21,.86); display:flex; flex-direction:column; align-items:center; gap:14px; padding:16px; }
  .bar { display:flex; gap:8px; align-items:center; flex-wrap:wrap; justify-content:center; }
  .bar :global(.seg) { width:220px; }
  .btn.on, .btn.on:hover:not(:disabled) { background:var(--accent); border-color:var(--accent); color:var(--accent-ink); }
  canvas { height:calc(100dvh - 82px); width:auto; max-width:100%; object-fit:contain; background:#fff; border-radius:6px; box-shadow:0 20px 60px rgba(0,0,0,.45); transition:filter .25s; }
  canvas.squint { filter:blur(3px); }
</style>
