<script lang="ts">
  import type { Snippet } from "svelte";
  import { ICON } from "../../lib/icons";

  let { title, step, done = false, meta, children }: { title: string; step?: number; done?: boolean; meta?: Snippet; children: Snippet } = $props();
</script>

<div class="card">
  <div class="card-h">
    {#if step}
      <span class="num" class:done>{#if done}{@html ICON.check}{:else}{step}{/if}</span>
    {/if}
    <h2>{title}</h2>
    {#if meta}<span class="meta">{@render meta()}</span>{/if}
  </div>
  <div class="card-b">{@render children()}</div>
</div>

<style>
  .card-h { display:flex; align-items:center; gap:10px; padding:14px 16px 0; }
  .card-h h2 { margin:0; font-size:13.5px; font-weight:600; }
  .num { width:22px; height:22px; border-radius:7px; background:var(--accent-soft); color:var(--accent); display:grid; place-items:center; font-size:12px; font-weight:700; }
  .num.done { background:var(--ok-soft); color:var(--ok); }
  .meta { margin-left:auto; color:var(--muted); font-size:12px; }
  .card-b { padding:14px 16px 16px; display:flex; flex-direction:column; gap:12px; }
</style>
