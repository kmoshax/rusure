<script lang="ts">
  import { session } from "../lib/session.svelte";
  import { playback } from "../lib/playback.svelte";
  import { captureAndDraw } from "../lib/app";

  let { open = $bindable(false), settings = $bindable(false) }: { open?: boolean; settings?: boolean } = $props();

  const SEEK_STEP_SECONDS = 5;
  const SHORTCUTS: [string, string[]][] = [
    ["Capture & draw", ["Enter"]],
    ["Play / pause", ["Space"]],
    ["Restart", ["R"]],
    ["Seek back / forward", ["←", "→"]],
    ["Slower / faster", ["[", "]"]],
    ["Reset / top view", ["V", "T"]],
    ["Paste an image", ["Ctrl", "V"]],
    ["Robot settings", [","]],
  ];

  function onKey(e: KeyboardEvent) {
    const target = e.target as HTMLElement;
    if (target.matches?.("input, select, textarea") || e.ctrlKey || e.metaKey || e.altKey) return;
    if (open) { open = false; e.preventDefault(); return; }
    if (settings) return;
    const key = e.key.length === 1 ? e.key.toLowerCase() : e.key;
    if (key === " ") { e.preventDefault(); playback.togglePlay(); }
    else if (key === "Enter" && target === document.body) { e.preventDefault(); captureAndDraw(); }
    else if (key === "r") { if (session.drawing) playback.restart(); }
    else if (key === "ArrowRight" || key === "ArrowLeft") { if (session.drawing) { e.preventDefault(); playback.seekBy(key === "ArrowRight" ? SEEK_STEP_SECONDS : -SEEK_STEP_SECONDS); } }
    else if (key === "[" || key === "]") playback.changeSpeed(key === "]" ? 1 : -1);
    else if (key === "v") playback.twin?.flyHome();
    else if (key === "t") playback.twin?.flyTop();
    else if (key === "?") open = true;
    else if (key === ",") settings = true;
  }
</script>

<svelte:window onkeydown={onKey} />

{#if open}
  <div class="help" role="presentation" onclick={() => (open = false)}><div class="modal">
    <h3>Keyboard shortcuts</h3>
    {#each SHORTCUTS as [action, keys] (action)}
      <div class="setting"><span>{action}</span><span>{#each keys as key (key)}<kbd>{key}</kbd>{/each}</span></div>
    {/each}
  </div></div>
{/if}

<style>
  .help { position:fixed; inset:0; background:rgba(28,30,34,.28); backdrop-filter:blur(2px); display:grid; place-items:center; z-index:11; }
  .modal { padding:20px 22px; width:min(340px, 90vw); }
  h3 { margin:0 0 12px; font-size:15px; font-weight:600; }
  .setting { font-size:13px; }
  .setting + .setting { padding-top:8px; margin-top:8px; }
  kbd { margin-left:3px; }
</style>
