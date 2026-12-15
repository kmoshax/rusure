<script lang="ts" module>
  interface SegmentOption<V> { value: V; label: string; icon?: string }
</script>

<script lang="ts" generics="T">
  let { options, value, onselect, compact = false, tabs = false, title }:
    { options: SegmentOption<T>[]; value: T; onselect: (value: T) => void; compact?: boolean; tabs?: boolean; title?: string } = $props();
</script>

<div class="seg" class:compact role={tabs ? "tablist" : undefined} {title}>
  {#each options as option (option.value)}
    <button class:on={option.value === value} role={tabs ? "tab" : undefined} onclick={() => onselect(option.value)}>{#if option.icon}{@html option.icon}{/if}{option.label}</button>
  {/each}
</div>

<style>
  .seg { display:flex; padding:3px; gap:2px; background:var(--sunken); border-radius:10px; }
  button { flex:1; background:transparent; color:var(--text-2); border:0; height:32px; padding:0 8px; font-size:12.5px; font-weight:500; border-radius:7px; cursor:pointer; display:flex; align-items:center; justify-content:center; gap:6px; transition:background .12s, color .12s; }
  button:hover { color:var(--text); }
  button.on { background:var(--surface); color:var(--text); font-weight:600; }
  button :global(svg) { width:15px; height:15px; }
  .compact { flex:none; }
  .compact button { padding:0 9px; font-size:12px; height:28px; font-family:var(--mono); }
</style>
