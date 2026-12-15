<script lang="ts">
  import type { Snippet } from "svelte";

  let { title, hint, children }: { title: string; hint: string; children: Snippet } = $props();
</script>

<div class="setting"><div><b>{title}</b><small>{hint}</small></div>{@render children()}</div>
