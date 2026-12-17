<script lang="ts">
  import Badge from "./ui/Badge.svelte";
  import { session } from "../lib/session.svelte";

  let { onhelp, onsettings }: { onhelp: () => void; onsettings: () => void } = $props();
</script>

<header>
  <div class="brand">
    <div class="logo"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20h9"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z"/></svg></div>
    <div><h1>rusure</h1><small>Squint to see it</small></div>
  </div>
  <div class="status">
    {#if session.engineReady}<Badge text="Engine ready" state="on" />
    {:else if session.engineFailed}<Badge text="Engine failed" state="bad" />
    {:else}<Badge text="Loading engine…" state="wait" />{/if}
    {#if session.robotOnline}<Badge text="Robot online" state="on" />
    {:else}<Badge text="Robot not connected" />{/if}
  </div>
  <div class="grow"></div>
  <span class="privacy" title="Images are processed locally with Rust compiled to WebAssembly.">
    <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>
    Runs entirely in your browser
  </span>
  <button class="btn settings" title="Robot settings and calibration (,)" onclick={onsettings}><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/></svg>Robot settings</button>
  <button class="iconbtn" title="Keyboard shortcuts (?)" aria-label="Keyboard shortcuts" onclick={onhelp}><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="6" width="20" height="12" rx="2"/><path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M8 14h8"/></svg></button>
</header>

<style>
  header { display:flex; align-items:center; gap:14px; padding:10px 20px; background:var(--surface); border-bottom:1px solid var(--line); flex-wrap:wrap; }
  .brand { display:flex; align-items:center; gap:10px; }
  .logo { width:32px; height:32px; border-radius:9px; background:var(--accent); color:#fff; display:grid; place-items:center; }
  .logo svg { width:18px; height:18px; }
  h1 { margin:0; font-size:16px; font-weight:700; letter-spacing:-.2px; line-height:1.1; }
  .brand small { display:block; color:var(--muted); font-size:12px; font-weight:500; }
  .status { display:flex; gap:8px; }
  .privacy { color:var(--muted); font-size:12px; display:flex; align-items:center; gap:6px; }
  @media (max-width: 1200px) {
    .privacy { display:none; }
  }
  @media (max-width: 760px) {
    header { padding:10px 14px; }
    .brand small { display:none; }
    .status { order:3; width:100%; }
  }
</style>
