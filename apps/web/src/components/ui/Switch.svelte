<script lang="ts">
  let { checked = $bindable(), onchange }: { checked: boolean; onchange?: () => void } = $props();
</script>

<label class="switch"><input type="checkbox" bind:checked {onchange}><i></i></label>

<style>
  .switch { position:relative; width:36px; height:20px; flex:none; }
  input { opacity:0; width:0; height:0; position:absolute; }
  i { position:absolute; inset:0; background:var(--line-2); border-radius:20px; cursor:pointer; transition:background .15s; }
  i::after { content:""; position:absolute; width:16px; height:16px; left:2px; top:2px; background:#fff; border-radius:50%; border:1px solid var(--line-2); transition:transform .15s; }
  input:checked + i { background:var(--accent); }
  input:checked + i::after { transform:translateX(16px); }
  input:focus-visible + i { outline:2px solid var(--accent); outline-offset:2px; }
</style>
