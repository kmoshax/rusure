<script lang="ts">
  import Transport from "./Transport.svelte";
  import { playback } from "../lib/playback.svelte";
  import { session } from "../lib/session.svelte";
  import { styleName } from "../lib/styles";

  let status = $state<"loading" | "ready" | "failed">("loading");

  async function mountTwin(stage: HTMLElement) {
    try {
      const { createTwin } = await import("../lib/twin/twin");
      playback.attachTwin(await createTwin(stage));
      status = "ready";
    } catch (error) {
      console.error(error);
      status = "failed";
    }
  }

  const angles = $derived(playback.servoAngles ? `${playback.servoAngles[0].toFixed(1)}° / ${playback.servoAngles[1].toFixed(1)}°` : "— / —");
</script>

<section class="card twin">
  <div class="toolbar">
    <span class="chip">{#if session.drawing}Style <b>{styleName(session.drawing.mode)}</b>{:else}No drawing yet{/if}</span>
    <span class="chip" class:down={playback.penDown}><span class="dot"></span><span>{playback.penDown ? "Pen down" : "Pen up"}</span></span>
    <span class="chip">Servos <b class="mono">{angles}</b></span>
    <div class="grow"></div>
    <button class="iconbtn" title="Top view (T)" aria-label="Top view" onclick={() => playback.twin?.flyTop()}><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="4" y="4" width="16" height="16" rx="2"/><circle cx="12" cy="12" r="2"/></svg></button>
    <button class="iconbtn" title="Reset view (V)" aria-label="Reset view" onclick={() => playback.twin?.flyHome()}><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 16V8a2 2 0 0 0-1-1.7l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.7l7 4a2 2 0 0 0 2 0l7-4a2 2 0 0 0 1-1.7z"/><path d="M3.3 7L12 12l8.7-5M12 22V12"/></svg></button>
  </div>
  <div class="stage" {@attach (stage) => { mountTwin(stage); }}>
    {#if status === "loading"}
      <div class="overlay-msg"><div><div class="spin"></div>Loading 3D robot…</div></div>
    {:else if status === "failed"}
      <div class="overlay-msg"><div><strong>3D robot unavailable</strong><br>Couldn't load the 3D model.<br>The paper preview still works.</div></div>
    {/if}
    {#if !session.drawing}
      <div class="empty"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><path d="M15 18l-6-6 6-6"/></svg>Choose a picture to watch the robot draw it</div>
    {/if}
  </div>
  <Transport />
</section>

<style>
  .twin { display:flex; flex-direction:column; min-height:0; overflow:hidden; }
  .toolbar { display:flex; align-items:center; gap:8px; padding:10px 12px; border-bottom:1px solid var(--line); flex-wrap:wrap; }
  .chip { display:inline-flex; align-items:center; gap:7px; height:30px; padding:0 10px; border-radius:var(--r-sm); background:var(--surface-2); border:1px solid var(--line); font-size:12.5px; color:var(--text-2); white-space:nowrap; }
  .chip b { color:var(--text); font-weight:600; }
  .dot { width:8px; height:8px; border-radius:50%; background:var(--dim); transition:background .15s, box-shadow .15s; }
  .chip.down { background:var(--accent-soft); border-color:var(--accent-line); color:var(--accent); }
  .chip.down .dot { background:var(--accent); }
  .stage { position:relative; flex:1; min-height:0; background:radial-gradient(ellipse 90% 80% at 50% 38%, #ffffff 0%, #f1efea 60%, #e7e4dd 100%); }
  .stage :global(canvas) { display:block; position:absolute; inset:0; }
  .overlay-msg { position:absolute; inset:0; display:grid; place-items:center; color:var(--muted); font-size:13px; text-align:center; padding:20px; pointer-events:none; }
  .overlay-msg strong { color:var(--text); }
  .empty { position:absolute; left:50%; bottom:16px; transform:translateX(-50%); color:var(--text-2); font-size:12.5px; background:rgba(255,255,255,.9); backdrop-filter:blur(6px); border:1px solid var(--line); padding:8px 14px; border-radius:999px; white-space:nowrap; pointer-events:none; display:flex; gap:8px; align-items:center; }
  .empty svg { width:15px; height:15px; color:var(--accent); }
  @media (max-width: 760px) {
    .twin { height:min(80vh, 640px); min-height:460px; }
  }
</style>
