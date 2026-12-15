<script lang="ts">
  import { toasts } from "../lib/toasts.svelte";
</script>

<div class="toasts">
  {#each toasts as toast (toast.id)}
    <div class="toast" class:err={toast.isError}>{toast.message}</div>
  {/each}
</div>

<style>
  .toasts { position:fixed; bottom:20px; left:50%; transform:translateX(-50%); display:flex; flex-direction:column; gap:8px; z-index:10; align-items:center; pointer-events:none; }
  .toast { display:flex; gap:9px; align-items:flex-start; background:var(--surface); border:1px solid var(--line); border-radius:var(--r); padding:10px 14px; font-size:13px; max-width:min(520px, 90vw); animation:toast-in .2s ease-out; }
  .toast::before { content:""; width:8px; height:8px; border-radius:50%; background:var(--ok); margin-top:6px; flex:none; }
  .toast.err::before { background:var(--err); }
  @keyframes toast-in { from { transform:translateY(8px); opacity:0; } }
</style>
