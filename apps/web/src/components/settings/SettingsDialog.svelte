<script lang="ts">
  import Segmented from "../ui/Segmented.svelte";
  import ShapeTab from "./ShapeTab.svelte";
  import CalibrateTab from "./CalibrateTab.svelte";
  import { session } from "../../lib/session.svelte";

  let { open = $bindable(false) }: { open?: boolean } = $props();

  type Tab = "shape" | "calibrate";
  const TABS: { value: Tab; label: string }[] = [
    { value: "shape", label: "Robot shape" },
    { value: "calibrate", label: "Calibrate" },
  ];
  let tab = $state<Tab>("shape");

  function onKey(e: KeyboardEvent) {
    if (open && e.key === "Escape") { open = false; e.stopPropagation(); }
  }
</script>

<svelte:window onkeydown={onKey} />

{#if open}
  <div class="backdrop" class:docked={tab === "calibrate"} role="presentation" onclick={(e) => e.target === e.currentTarget && (open = false)}>
    <div class="modal dialog" role="dialog" aria-modal="true" aria-label="Robot settings">
      <header>
        <h3>Robot settings</h3>
        <div class="tabs"><Segmented options={TABS} value={tab} onselect={(v) => (tab = v)} tabs /></div>
        <button class="iconbtn" title="Close (Esc)" aria-label="Close" onclick={() => (open = false)}><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M6 6l12 12M18 6L6 18"/></svg></button>
      </header>

      <div class="body">
        {#if tab === "shape"}<ShapeTab />{:else}<CalibrateTab />{/if}
      </div>

      <footer class:online={session.robotOnline}>
        <span class="dot"></span>
        <span>
          {#if session.robotOnline}
            Robot connected. Changes go to the real robot and to the 3D robot.
          {:else}
            Robot not connected. Everything still works on the 3D robot; join the <b>rusure-setup</b> Wi-Fi to drive the real one.
          {/if}
        </span>
      </footer>
    </div>
  </div>
{/if}

<style>
  .backdrop { position:fixed; inset:0; z-index:12; background:rgba(28,30,34,.32); backdrop-filter:blur(3px); display:grid; place-items:center; padding:16px; }
  /* Calibrating: slide to the right and drop the blur, so the 3D robot stays in view while the pen moves. */
  .docked { background:transparent; backdrop-filter:none; place-items:center end; pointer-events:none; }
  .docked .dialog { pointer-events:auto; }
  .docked .dialog { width:min(600px, 100%); }
  .dialog { width:min(880px, 100%); max-height:calc(100dvh - 32px); display:flex; flex-direction:column; overflow:hidden; box-shadow:0 24px 70px rgba(0,0,0,.22); }
  header { display:flex; align-items:center; gap:14px; padding:14px 16px; border-bottom:1px solid var(--line); }
  h3 { margin:0; font-size:15px; font-weight:650; white-space:nowrap; }
  .tabs { flex:1; display:flex; justify-content:center; }
  .tabs :global(.seg) { width:min(300px, 100%); }
  .body { padding:18px; overflow:auto; }
  footer { display:flex; align-items:center; gap:8px; padding:11px 16px; border-top:1px solid var(--line); font-size:12px; color:var(--muted); background:var(--surface-2); }
  .dot { width:8px; height:8px; border-radius:50%; background:var(--dim); flex:none; }
  .online .dot { background:var(--ok); box-shadow:0 0 0 3px var(--ok-soft); }
</style>
