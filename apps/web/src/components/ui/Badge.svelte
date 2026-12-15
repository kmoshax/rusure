<script lang="ts">
  let { text, state = "" }: { text: string; state?: "" | "wait" | "on" | "bad" } = $props();
</script>

<span class="badge {state}">{text}</span>

<style>
  .badge { display:inline-flex; align-items:center; gap:7px; font-size:12px; font-weight:500; padding:5px 10px; border-radius:999px; background:var(--sunken); color:var(--text-2); white-space:nowrap; }
  .badge::before { content:""; width:7px; height:7px; border-radius:50%; background:var(--dim); }
  .wait { background:var(--warn-soft); color:var(--warn); } .wait::before { background:var(--warn); animation:pulse 1.2s ease-in-out infinite; }
  .on   { background:var(--ok-soft);   color:var(--ok); }   .on::before   { background:var(--ok); }
  .bad  { background:var(--err-soft);  color:var(--err); }  .bad::before  { background:var(--err); }
  @keyframes pulse { 50% { opacity:.35; } }
</style>
