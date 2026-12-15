<script lang="ts">
  import { session } from "../lib/session.svelte";
</script>

{#if session.busy}
  <div class="busy"><div class="modal"><div class="spin"></div><b>Turning the picture into lines…</b><small>This can take a few seconds</small></div></div>
{/if}

<style>
  .busy { position:fixed; inset:0; background:rgba(244,243,239,.6); backdrop-filter:blur(3px); display:grid; place-items:center; z-index:9; }
  .modal { padding:24px 30px; text-align:center; min-width:260px; }
  b { display:block; font-weight:600; }
  small { display:block; color:var(--muted); margin-top:3px; font-size:12px; }
</style>
