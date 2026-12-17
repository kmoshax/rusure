<script lang="ts">
  import Card from "./ui/Card.svelte";
  import { session } from "../lib/session.svelte";
  import { redrawWithStyle } from "../lib/app";
  import { STYLES } from "../lib/styles";
  import type { Style } from "../lib/types";

  function choose(style: Style) {
    session.style = style;
    redrawWithStyle();
  }
</script>

<Card title="Drawing style" step={2} done={!!session.drawing}>
  <div class="styles">
    {#each STYLES as style (style.value)}
      <button class:on={session.style === style.value} onclick={() => choose(style.value)}>
        <span class="gl">{@html style.icon}</span><div><b>{style.name}</b><span>{style.hint}</span></div>
      </button>
    {/each}
  </div>
  <p class="hint">The robot draws loose lines that hide its wobble. Up close it looks like scribbles: <b>squint and the picture appears.</b></p>
</Card>

<style>
  .styles { display:grid; grid-template-columns:repeat(auto-fit,minmax(140px,1fr)); gap:8px; }
  button { text-align:left; background:var(--surface); border:1px solid var(--line); border-radius:var(--r); padding:10px 11px; cursor:pointer; color:var(--text); display:flex; gap:10px; align-items:flex-start; transition:border-color .12s, background .12s, box-shadow .12s; }
  button:hover { border-color:var(--line-2); background:var(--surface-2); }
  button.on { border-color:var(--accent); background:var(--accent-soft); box-shadow:0 0 0 1px var(--accent) inset; }
  .gl { width:28px; height:28px; margin-top:1px; border-radius:8px; background:var(--sunken); color:var(--text-2); display:grid; place-items:center; flex:none; }
  button.on .gl { background:var(--accent); color:#fff; }
  .gl :global(svg) { width:16px; height:16px; }
  b { display:block; font-size:13px; font-weight:600; }
  div > span { display:block; font-size:11.5px; color:var(--muted); margin-top:1px; line-height:1.3; }
  .hint { color:var(--muted); font-size:12.5px; margin:0; }
</style>
